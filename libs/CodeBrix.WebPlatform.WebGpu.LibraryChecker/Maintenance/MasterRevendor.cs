using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading;
using System.Threading.Tasks;
using CodeBrix.RustTools.Projects;
using CodeBrix.WebPlatform.WebGpu.LibraryChecker.Platform;

namespace CodeBrix.WebPlatform.WebGpu.LibraryChecker.Maintenance;

/// <summary>
/// Re-vendors one crate set under THE MASTER-COPY RULE (<see cref="CrateMasters"/>): every crate an
/// upstream package provides is taken from that package's crates (the furthest-upstream provider),
/// byte for byte; only crates no upstream package provides are fetched from crates.io. cargo alone
/// cannot do that (<c>cargo vendor</c> downloads every crate of a lock), so it runs in two steps,
/// in scratch folders outside the repository, with a cargo home folder of its own:
/// <list type="number">
/// <item>RESOLVE AND FETCH (the network): the crate set's Cargo.toml and src/ with, in its cargo
/// configuration, a <c>[patch.crates-io]</c> table that names EVERY master crate by path (the masters
/// unpacked into a scratch folder), seeded with the set's current Cargo.lock minus the master crates
/// (so that nothing else moves); <c>cargo update --workspace</c> resolves (from the index only - no
/// crate is downloaded); a crate of an upstream package's name that cargo would still take from
/// crates.io (a requirement the master's version does not meet) stops the run here, before anything
/// is downloaded; then <c>cargo vendor --locked --versioned-dirs</c> downloads the crates no master
/// provides, and only those (the cargo home's download cache is checked afterwards).</item>
/// <item>RESOLVE FROM THE MASTERS (offline): a second copy of the set whose cargo configuration
/// replaces crates.io with ONE directory source - the masters plus the crates just downloaded -
/// resolves the lock that is kept (every crate a crates.io entry with its checksum, as before);
/// its crates must be exactly those of step 1.</item>
/// </list>
/// Then the vendor folder is brought in step: each crate folder that is already identical stays
/// untouched, each other one is replaced by its source (the master's folder, or the downloaded one),
/// and folders the set no longer needs are removed; the lock replaces the set's Cargo.lock.
/// </summary>
public sealed class MasterRevendor
{
    /// <summary>The name of the directory source the second step points crates.io at.</summary>
    public const string MastersSourceName = "codebrix-masters";

    private static readonly Regex NameLine = new Regex("^name = \"(?<name>[^\"]+)\"\\s*$", RegexOptions.Multiline | RegexOptions.CultureInvariant);
    private static readonly Regex SourceLine = new Regex("^source = \"", RegexOptions.Multiline | RegexOptions.CultureInvariant);

    private readonly RevendorTarget _target;
    private readonly TextWriter _output;

    /// <summary>
    /// Creates the step for one crate set.
    /// </summary>
    /// <param name="target">The crate set, its vendor folder and its masters.</param>
    /// <param name="output">Where progress lines go.</param>
    public MasterRevendor(RevendorTarget target, TextWriter output)
    {
        ArgumentNullException.ThrowIfNull(target);
        _target = target;
        _output = output ?? TextWriter.Null;
    }

    /// <summary>
    /// What a re-vendoring would take from where, read from the set's CURRENT Cargo.lock and the
    /// masters, without running cargo or touching anything (<c>LibraryChecker revendor --plan</c>).
    /// </summary>
    public RevendorPlan Plan()
    {
        var lockFile = File.Exists(_target.LockFile) ? CargoLockFile.Load(_target.LockFile) : new CargoLockFile();
        return RevendorPlan.From(_target, lockFile);
    }

    /// <summary>
    /// Re-vendors the crate set (see the class summary).
    /// </summary>
    /// <param name="update">False (the default): seed the resolve with the set's current Cargo.lock,
    /// so that a crate no master provides keeps its version while it still meets the requirements.
    /// True: resolve those crates fresh (each to its newest compatible version). The master crates
    /// are the masters' versions either way.</param>
    /// <param name="cancellationToken">Stops cargo.</param>
    /// <returns>What was taken from where and what changed.</returns>
    /// <exception cref="MaintenanceException">cargo failed, or the set needs a crate of an upstream
    /// package's name that its master does not provide.</exception>
    public Task<RevendorReport> RunAsync(bool update = false, CancellationToken cancellationToken = default)
        => RunAsync(update, offline: false, cancellationToken);

    /// <summary>
    /// Re-vendors the crate set, optionally without the network: then every crate must come from
    /// the masters (the tests' form; a set that needs a crate from crates.io stops).
    /// </summary>
    /// <param name="update">See <see cref="RunAsync(bool, CancellationToken)"/>.</param>
    /// <param name="offline">True to run cargo offline throughout.</param>
    /// <param name="cancellationToken">Stops cargo.</param>
    /// <returns>What was taken from where and what changed.</returns>
    /// <exception cref="MaintenanceException">cargo failed, the set needs a crate of an upstream
    /// package's name that its master does not provide, or (offline) a crate from crates.io.</exception>
    internal async Task<RevendorReport> RunAsync(bool update, bool offline, CancellationToken cancellationToken)
    {
        if (!File.Exists(_target.Manifest))
        {
            throw new MaintenanceException($"The {_target.Label} crate set's manifest '{_target.Manifest}' does not exist; nothing to vendor.");
        }

        var scratch = Path.Combine(Path.GetTempPath(), "codebrix-revendor-" + Guid.NewGuid().ToString("N"));
        try
        {
            var sources = Path.Combine(scratch, "sources");
            _output.WriteLine($"  [{_target.Label}] unpacking the master crates of {_target.Masters.Describe()} ...");
            var masters = _target.Masters.Unpack(sources);
            var cargo = new CargoRunner(Path.Combine(scratch, "cargo-home"));

            // Step 1: resolve against crates.io with every master patched in by path, then fetch
            // only what no master provides.
            var resolve = Path.Combine(scratch, "resolve");
            CopyCrateSet(resolve);
            WriteText(Path.Combine(resolve, ".cargo", "config.toml"), PatchTable(masters.Select(m => (m.Crate, m.Folder)).ToList()));
            var oldLockText = File.Exists(_target.LockFile) ? File.ReadAllText(_target.LockFile) : null;
            if (!update && oldLockText != null)
            {
                WriteText(Path.Combine(resolve, CargoLockFile.FileName), SeedLock(oldLockText, _target.Masters));
            }

            _output.WriteLine($"  [{_target.Label}] resolving against crates.io, with every master crate patched in by path (the index only) ...");
            await Cargo(cargo, resolve, cancellationToken, offline ? new[] { "update", "--workspace", "--offline" } : new[] { "update", "--workspace" }).ConfigureAwait(false);
            var firstLock = CargoLockFile.Load(Path.Combine(resolve, CargoLockFile.FileName));
            var refused = MastersFromRegistry(firstLock, _target.Masters);
            if (refused.Count > 0)
            {
                throw new MaintenanceException(
                    $"The {_target.Label} crate set needs crates of names an upstream package provides at versions it does not provide. Such a crate is NEVER taken from crates.io (the master-copy rule), and nothing was downloaded or changed:{Environment.NewLine}  "
                    + string.Join(Environment.NewLine + "  ", refused)
                    + $"{Environment.NewLine}Change the requirement so that the master's version meets it, or wait for an upstream release that carries the version needed.");
            }

            var fetched = Path.Combine(scratch, "fetched");
            var toFetch = firstLock.Packages.Where(p => p.IsRegistry).ToList();
            if (toFetch.Count > 0 && offline)
            {
                throw new MaintenanceException($"Offline, but the {_target.Label} crate set needs crates no upstream package provides ({string.Join(", ", toFetch.Select(p => p.Name + " " + p.Version))}); nothing was changed.");
            }

            if (toFetch.Count > 0)
            {
                _output.WriteLine($"  [{_target.Label}] fetching from crates.io the {toFetch.Count} crates no upstream package provides ...");
                await Cargo(cargo, resolve, cancellationToken, "vendor", "--locked", "--versioned-dirs", fetched).ConfigureAwait(false);
            }

            var downloaded = DownloadedCrates(cargo.CargoHome);
            var unexpected = downloaded.Where(file => !toFetch.Any(p => file == p.Name + "-" + p.Version + ".crate")).ToList();
            if (unexpected.Count > 0)
            {
                throw new MaintenanceException($"cargo downloaded crates it was not asked for ({string.Join(", ", unexpected)}); nothing was changed.");
            }

            foreach (var package in toFetch)
            {
                var folder = Path.Combine(fetched, package.Name + "-" + package.Version);
                if (!Directory.Exists(folder))
                {
                    throw new MaintenanceException($"cargo vendor wrote no folder for {package.Name} {package.Version}; nothing was changed.");
                }

                Directory.Move(folder, Path.Combine(sources, package.Name + "-" + package.Version));
            }

            // Step 2: resolve offline from the masters and the fetched crates alone.
            var final = Path.Combine(scratch, "final");
            CopyCrateSet(final);
            WriteText(Path.Combine(final, ".cargo", "config.toml"), DirectorySource(sources));
            WriteText(Path.Combine(final, CargoLockFile.FileName), RegistryEntriesOnly(File.ReadAllText(Path.Combine(resolve, CargoLockFile.FileName)), _target.Masters));
            _output.WriteLine($"  [{_target.Label}] resolving offline from the masters and the fetched crates ...");
            await Cargo(cargo, final, cancellationToken, "update", "--workspace", "--offline").ConfigureAwait(false);
            var newLockText = File.ReadAllText(Path.Combine(final, CargoLockFile.FileName));
            var newLock = CargoLockFile.Parse(newLockText, _target.LockFile);
            var differ = SameCrates(firstLock, newLock, _target.Masters);
            if (differ != null)
            {
                throw new MaintenanceException($"The offline resolve from the masters chose other crates than the first resolve ({differ}); nothing was changed.");
            }

            // The vendor folder and the lock.
            var entries = Select(newLock, _target.Masters, _target.KeepsPrivateCopies);
            var sourceFolders = new Dictionary<string, string>(StringComparer.Ordinal);
            foreach (var entry in entries.Where(e => e.Vendored))
            {
                sourceFolders[entry.FolderName] = entry.Source == null
                    ? Path.Combine(sources, entry.FolderName)
                    : masters.First(m => m.Crate.Name == entry.Name && m.Crate.Version == entry.Version).Folder;
            }

            var sync = Sync(_target.Vendor, sourceFolders);
            var lockChanged = !string.Equals(oldLockText, newLockText, StringComparison.Ordinal);
            if (lockChanged)
            {
                WriteText(_target.LockFile, newLockText);
            }

            return new RevendorReport(_target, entries, toFetch.Select(p => p.Name + " " + p.Version).ToList(), sync, lockChanged);
        }
        finally
        {
            DeleteQuietly(scratch);
        }
    }

    /// <summary>
    /// The cargo configuration of the first step: a <c>[patch.crates-io]</c> table naming every
    /// master crate by path. A name carried in several versions gets one entry per version (the
    /// first under the crate's name, the others under a key of their own with
    /// <c>package = "name"</c>).
    /// </summary>
    /// <param name="masters">Each master crate with the folder it was unpacked to.</param>
    internal static string PatchTable(IReadOnlyList<(SnapshotCrate Crate, string Folder)> masters)
    {
        ArgumentNullException.ThrowIfNull(masters);
        var text = new StringBuilder();
        text.Append("# Written by LibraryChecker revendor: every master crate by path, so that cargo never downloads one.\n");
        text.Append("[patch.crates-io]\n");
        var counts = new Dictionary<string, int>(StringComparer.Ordinal);
        foreach (var (crate, folder) in masters.OrderBy(m => m.Crate.Name, StringComparer.Ordinal).ThenBy(m => m.Crate.Version, StringComparer.Ordinal))
        {
            counts.TryGetValue(crate.Name, out var count);
            counts[crate.Name] = count + 1;
            var key = count == 0 ? crate.Name : crate.Name + "-codebrix-master-" + count;
            var package = count == 0 ? string.Empty : ", package = " + TomlString(crate.Name);
            text.Append(TomlString(key)).Append(" = { path = ").Append(TomlString(folder)).Append(package).Append(" }\n");
        }

        return text.ToString();
    }

    /// <summary>The cargo configuration of the second step: crates.io replaced by one directory source.</summary>
    /// <param name="folder">The folder of the masters and the fetched crates.</param>
    internal static string DirectorySource(string folder)
        => "# Written by LibraryChecker revendor: the masters and the fetched crates, offline.\n"
            + $"[source.crates-io]\nreplace-with = {TomlString(MastersSourceName)}\n\n[source.{MastersSourceName}]\ndirectory = {TomlString(folder)}\n";

    /// <summary>
    /// The seed lock of the first step: the set's lock without the entries of crates an upstream
    /// package provides (they come in by path, from the masters); every other entry keeps its
    /// version while it still meets the requirements.
    /// </summary>
    /// <param name="lockText">The set's current Cargo.lock.</param>
    /// <param name="masters">The masters.</param>
    internal static string SeedLock(string lockText, CrateMasters masters)
    {
        ArgumentNullException.ThrowIfNull(masters);
        return KeepEntries(lockText, (name, _) => !masters.Provides(name));
    }

    /// <summary>
    /// The seed lock of the second step: the first step's lock without its path entries of the
    /// masters (the second step takes them from the directory source as crates.io entries).
    /// </summary>
    /// <param name="lockText">The first step's Cargo.lock.</param>
    /// <param name="masters">The masters.</param>
    internal static string RegistryEntriesOnly(string lockText, CrateMasters masters)
    {
        ArgumentNullException.ThrowIfNull(masters);
        return KeepEntries(lockText, (name, hasSource) => hasSource || !masters.Provides(name));
    }

    /// <summary>
    /// The crates of a lock that cargo would take from crates.io although an upstream package
    /// provides their name (the master's versions do not meet a requirement), each with what needs
    /// it and what the master provides.
    /// </summary>
    /// <param name="lockFile">The first step's lock.</param>
    /// <param name="masters">The masters.</param>
    internal static IReadOnlyList<string> MastersFromRegistry(CargoLockFile lockFile, CrateMasters masters)
    {
        ArgumentNullException.ThrowIfNull(lockFile);
        ArgumentNullException.ThrowIfNull(masters);
        var refused = new List<string>();
        foreach (var package in lockFile.Packages.Where(p => !p.IsLocal && masters.Provides(p.Name)))
        {
            var source = masters.SourceOf(package.Name);
            var needers = lockFile.Packages
                .Where(p => p.Dependencies.Any(d => d == package.Name || d.StartsWith(package.Name + " " + package.Version, StringComparison.Ordinal)))
                .Select(p => p.Name + " " + p.Version)
                .ToList();
            refused.Add($"{package.Name} {package.Version} (needed by {(needers.Count == 0 ? "the crate set" : string.Join(", ", needers))}): {source.Label} provides {package.Name} {string.Join(" and ", masters.MasterVersions(package.Name))}");
        }

        return refused;
    }

    /// <summary>
    /// What the vendor folder holds for a lock: every crates.io entry of it - those an upstream
    /// package provides only when the folder keeps private copies.
    /// </summary>
    /// <param name="lockFile">The lock.</param>
    /// <param name="masters">The masters.</param>
    /// <param name="keepsPrivateCopies">True when the folder also holds copies of the master crates.</param>
    /// <exception cref="MaintenanceException">A crate of an upstream package's name is at a version its master does not carry.</exception>
    internal static IReadOnlyList<RevendorEntry> Select(CargoLockFile lockFile, CrateMasters masters, bool keepsPrivateCopies)
    {
        ArgumentNullException.ThrowIfNull(lockFile);
        ArgumentNullException.ThrowIfNull(masters);
        var entries = new List<RevendorEntry>();
        foreach (var package in lockFile.Packages.Where(p => !p.IsLocal).OrderBy(p => p.Name, StringComparer.Ordinal).ThenBy(p => p.Version, StringComparer.Ordinal))
        {
            var source = masters.SourceOf(package.Name);
            if (source != null && masters.Master(package.Name, package.Version) == null)
            {
                throw new MaintenanceException($"{package.Name} {package.Version}: {source.Label} provides {package.Name} {string.Join(" and ", masters.MasterVersions(package.Name))}, not this version; nothing was changed.");
            }

            entries.Add(new RevendorEntry(package.Name, package.Version, source, source == null || keepsPrivateCopies));
        }

        return entries;
    }

    /// <summary>
    /// Brings a vendor folder in step with its sources: a crate folder already identical to its
    /// source (the same files, byte for byte) is left untouched, any other is replaced by a copy of
    /// its source, and folders not named are removed.
    /// </summary>
    /// <param name="vendor">The vendor folder (created when missing).</param>
    /// <param name="sources">Each crate folder name the vendor folder must hold, with its source folder.</param>
    internal static VendorSync Sync(string vendor, IReadOnlyDictionary<string, string> sources)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(vendor);
        ArgumentNullException.ThrowIfNull(sources);
        Directory.CreateDirectory(vendor);
        var unchanged = new List<string>();
        var replaced = new List<string>();
        var added = new List<string>();
        var removed = new List<string>();
        foreach (var (folder, source) in sources.OrderBy(s => s.Key, StringComparer.Ordinal))
        {
            var target = Path.Combine(vendor, folder);
            if (Directory.Exists(target))
            {
                if (SameFolder(target, source))
                {
                    unchanged.Add(folder);
                    continue;
                }

                Directory.Delete(target, recursive: true);
                replaced.Add(folder);
            }
            else
            {
                added.Add(folder);
            }

            MasterSource.CopyFolder(source, target);
        }

        foreach (var folder in Directory.EnumerateDirectories(vendor).Select(Path.GetFileName).OrderBy(f => f, StringComparer.Ordinal).ToList())
        {
            if (!sources.ContainsKey(folder))
            {
                Directory.Delete(Path.Combine(vendor, folder), recursive: true);
                removed.Add(folder);
            }
        }

        return new VendorSync(unchanged, replaced, added, removed);
    }

    /// <summary>True when two folders hold the same files with the same bytes.</summary>
    /// <param name="first">One folder.</param>
    /// <param name="second">The other.</param>
    internal static bool SameFolder(string first, string second)
    {
        static List<string> Files(string folder) => Directory.EnumerateFiles(folder, "*", SearchOption.AllDirectories)
            .Select(f => Path.GetRelativePath(folder, f).Replace('\\', '/'))
            .OrderBy(f => f, StringComparer.Ordinal)
            .ToList();
        var a = Files(first);
        var b = Files(second);
        if (!a.SequenceEqual(b, StringComparer.Ordinal))
        {
            return false;
        }

        foreach (var file in a)
        {
            var left = new FileInfo(Path.Combine(first, file));
            var right = new FileInfo(Path.Combine(second, file));
            if (left.Length != right.Length || !File.ReadAllBytes(left.FullName).AsSpan().SequenceEqual(File.ReadAllBytes(right.FullName)))
            {
                return false;
            }
        }

        return true;
    }

    private static string SameCrates(CargoLockFile first, CargoLockFile second, CrateMasters masters)
    {
        static IEnumerable<string> Keys(CargoLockFile lockFile, Func<CargoLockPackage, bool> wanted)
            => lockFile.Packages.Where(wanted).Select(p => p.Name + " " + p.Version).OrderBy(k => k, StringComparer.Ordinal);
        var before = Keys(first, p => p.IsRegistry || (p.IsLocal && masters.Provides(p.Name))).ToList();
        var after = Keys(second, p => !p.IsLocal).ToList();
        if (before.SequenceEqual(after, StringComparer.Ordinal))
        {
            return null;
        }

        var lost = before.Except(after, StringComparer.Ordinal).ToList();
        var gained = after.Except(before, StringComparer.Ordinal).ToList();
        return $"only in the first: {(lost.Count == 0 ? "none" : string.Join(", ", lost))}; only in the second: {(gained.Count == 0 ? "none" : string.Join(", ", gained))}";
    }

    /// <summary>The lock text with only the [[package]] entries <paramref name="keep"/> accepts.</summary>
    /// <param name="lockText">A Cargo.lock as cargo writes it.</param>
    /// <param name="keep">Gets each entry's name and whether it has a source line.</param>
    internal static string KeepEntries(string lockText, Func<string, bool, bool> keep)
    {
        ArgumentNullException.ThrowIfNull(lockText);
        ArgumentNullException.ThrowIfNull(keep);
        const string marker = "[[package]]";
        var parts = lockText.Split(marker);
        var text = new StringBuilder(parts[0]);
        foreach (var part in parts.Skip(1))
        {
            var name = NameLine.Match(part);
            if (name.Success && keep(name.Groups["name"].Value, SourceLine.IsMatch(part)))
            {
                text.Append(marker).Append(part);
            }
        }

        return text.ToString();
    }

    private void CopyCrateSet(string destination)
    {
        Directory.CreateDirectory(destination);
        File.Copy(_target.Manifest, Path.Combine(destination, "Cargo.toml"));
        var source = Path.Combine(_target.CrateSet, "src");
        if (Directory.Exists(source))
        {
            MasterSource.CopyFolder(source, Path.Combine(destination, "src"));
        }
    }

    private static async Task Cargo(CargoRunner cargo, string folder, CancellationToken cancellationToken, params string[] arguments)
    {
        var run = await cargo.RunAsync(folder, arguments, cancellationToken).ConfigureAwait(false);
        if (!run.Success)
        {
            throw new MaintenanceException($"`{run.CommandLine}` failed (exit code {run.ExitCode}); nothing was changed:{Environment.NewLine}{run.ErrorSummary}");
        }
    }

    private static IReadOnlyList<string> DownloadedCrates(string cargoHome)
    {
        var cache = Path.Combine(cargoHome, "registry", "cache");
        return Directory.Exists(cache)
            ? Directory.EnumerateFiles(cache, "*.crate", SearchOption.AllDirectories).Select(Path.GetFileName).OrderBy(f => f, StringComparer.Ordinal).ToList()
            : Array.Empty<string>();
    }

    private static string TomlString(string value) => "\"" + value.Replace("\\", "\\\\").Replace("\"", "\\\"") + "\"";

    private static void WriteText(string path, string text)
    {
        Directory.CreateDirectory(Path.GetDirectoryName(path));
        File.WriteAllText(path, text, new UTF8Encoding(false));
    }

    private static void DeleteQuietly(string directory)
    {
        try
        {
            if (Directory.Exists(directory))
            {
                Directory.Delete(directory, recursive: true);
            }
        }
        catch (Exception exception) when (exception is IOException or UnauthorizedAccessException)
        {
            // Best effort: a scratch folder.
        }
    }
}
