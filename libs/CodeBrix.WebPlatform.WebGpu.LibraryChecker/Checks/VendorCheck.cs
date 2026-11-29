using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using CodeBrix.RustTools.Projects;
using CodeBrix.RustTools.Vendoring;
using CodeBrix.WebPlatform.WebGpu.LibraryChecker.Platform;

namespace CodeBrix.WebPlatform.WebGpu.LibraryChecker.Checks;

/// <summary>
/// Confirms that each vendor folder (the WebGpu package's, and the Graphics and Animation
/// packages' own) is an exact, untouched copy of the crates its crate set's derivation names (see
/// <see cref="VendoredSet"/>), each identical to its master where an upstream package provides it
/// and as crates.io published it only where none does (THE MASTER-COPY RULE,
/// <see cref="CrateMasters"/>), and that git neither hides nor rewrites any file inside them.
/// </summary>
public static class VendorCheck
{
    /// <summary>
    /// Verifies the WebGpu package's vendor folder against the derived set and THE MASTER-COPY
    /// RULE: every crate of the set is present and untouched (each file matches its
    /// <c>.cargo-checksum.json</c> entry, nothing added, nothing missing), no other crate is there,
    /// and every crate is IDENTICAL TO ITS MASTER where an upstream package (the platform) provides
    /// its name - the same version and the same <c>.cargo-checksum.json</c>, even when the master
    /// differs from what crates.io published, as a patched master does - and AS CRATES.IO PUBLISHED
    /// IT only where none does.
    /// </summary>
    /// <param name="layout">The repository's folders.</param>
    /// <param name="set">The crates the vendor folder must hold.</param>
    /// <param name="masters">The upstream packages whose crates are the masters (the platform).</param>
    public static CheckResult Crates(RepositoryLayout layout, VendoredSet set, CrateMasters masters)
    {
        ArgumentNullException.ThrowIfNull(layout);
        ArgumentNullException.ThrowIfNull(set);
        ArgumentNullException.ThrowIfNull(masters);
        var vendor = VendorFolder.Load(layout.Vendor);
        var report = VendorVerifier.Verify(vendor, new CargoLockFile { FilePath = layout.CrateSetLock, Packages = set.Packages });
        var problems = report.Issues.Select(i => i.Kind switch
        {
            VendorIssueKind.MissingCrate => i.Message + $" ({set.Description}); run `LibraryChecker revendor webgpu`",
            VendorIssueKind.UnexpectedCrate => i.Message + $" ({set.Description}); run `LibraryChecker revendor webgpu`, which removes it",
            VendorIssueKind.ModifiedFile or VendorIssueKind.MissingFile or VendorIssueKind.ExtraFile => i.Message + "; vendored crates are never edited - run `LibraryChecker revendor webgpu` to restore it",
            _ => i.Message,
        }).ToList();
        var notes = new List<string> { $"{report.CratesChecked} crates, {report.FilesChecked} files hashed; the set: {set.Description}" };
        var vendored = Directory.Exists(layout.Vendor) ? CrateSnapshot.FromDirectory(layout.Vendor) : CrateSnapshot.Empty(layout.Vendor);
        var (masterProblems, masterNotes) = CompareWithMasters(vendored, set.Packages, masters);
        problems.AddRange(masterProblems);
        notes.AddRange(masterNotes);
        return new CheckResult(
            "Vendored crates: the wgpu crates are untouched, exactly the crate set's " + set.ShortName + ", each identical to its master where an upstream package provides it and as crates.io published it only where none does",
            problems,
            notes);
    }

    /// <summary>
    /// Verifies the Graphics package's vendor folder against its own crates (the Graphics crate
    /// set's lock minus what the WebGpu package and the platform carry): every one present,
    /// untouched and as crates.io published it, and no other crate there.
    /// </summary>
    /// <param name="layout">The repository's folders.</param>
    /// <param name="set">The Graphics package's own crates.</param>
    /// <param name="masters">The Graphics package's masters (the platform, then the WebGpu package).</param>
    public static CheckResult GraphicsCrates(RepositoryLayout layout, VendoredSet set, CrateMasters masters) => BundleCrates(layout, BundlePackage.Graphics, set, masters);

    /// <summary>
    /// Verifies the Animation package's vendor folder against its own crates (the Animation crate
    /// set's lock minus what the WebGpu package and the platform carry): every one present,
    /// untouched and as crates.io published it, and no other crate there.
    /// </summary>
    /// <param name="layout">The repository's folders.</param>
    /// <param name="set">The Animation package's own crates.</param>
    /// <param name="masters">The Animation package's masters (the platform, then the WebGpu package).</param>
    public static CheckResult AnimationCrates(RepositoryLayout layout, VendoredSet set, CrateMasters masters) => BundleCrates(layout, BundlePackage.Animation, set, masters);

    /// <summary>
    /// Verifies a package's vendor folder against its own crates (its crate set's lock minus what
    /// the WebGpu package and the platform carry): every one present and untouched, no other crate
    /// there, and every one as crates.io published it (no upstream package provides it: a crate one
    /// provides is never vendored here - it is the master's, THE MASTER-COPY RULE).
    /// </summary>
    /// <param name="layout">The repository's folders.</param>
    /// <param name="package">The package (Graphics or Animation).</param>
    /// <param name="set">The package's own crates.</param>
    /// <param name="masters">The package's masters (the platform, then the WebGpu package).</param>
    public static CheckResult BundleCrates(RepositoryLayout layout, BundlePackage package, VendoredSet set, CrateMasters masters)
    {
        ArgumentNullException.ThrowIfNull(layout);
        ArgumentNullException.ThrowIfNull(package);
        ArgumentNullException.ThrowIfNull(set);
        ArgumentNullException.ThrowIfNull(masters);
        var vendor = VendorFolder.Load(package.Vendor(layout));
        var report = VendorVerifier.Verify(vendor, new CargoLockFile { FilePath = package.CrateSetLock(layout), Packages = set.Packages });
        var revendor = $"`LibraryChecker revendor {package.Label.ToLowerInvariant()}`";
        var problems = report.Issues.Select(i => i.Kind switch
        {
            VendorIssueKind.MissingCrate or VendorIssueKind.UnexpectedCrate => i.Message + $" ({set.Description}); re-vendor the {package.Label} crate set ({revendor}, {package.UpgradeNotesShown})",
            VendorIssueKind.ModifiedFile or VendorIssueKind.MissingFile or VendorIssueKind.ExtraFile => i.Message + $"; vendored crates are never edited - restore the crate as crates.io published it ({revendor}, {package.UpgradeNotesShown})",
            _ => i.Message,
        }).ToList();
        var notes = new List<string> { $"{report.CratesChecked} crates, {report.FilesChecked} files hashed; the set: {set.Description}" };
        var folder = package.Vendor(layout);
        var vendored = Directory.Exists(folder) ? CrateSnapshot.FromDirectory(folder) : CrateSnapshot.Empty(folder);
        var (masterProblems, masterNotes) = CompareWithMasters(vendored, set.Packages, masters);
        problems.AddRange(masterProblems);
        notes.AddRange(masterNotes);
        return new CheckResult(
            $"Vendored crates: the {package.Label} package's crates are untouched, exactly the {package.Label} crate set's " + set.ShortName + ", as crates.io published them (no upstream package provides them)",
            problems,
            notes);
    }

    /// <summary>
    /// THE MASTER-COPY RULE for a vendor folder: a crate whose name an upstream package provides is
    /// that package's copy (same version, same <c>.cargo-checksum.json</c>); any other crate is as
    /// crates.io published it (its checksum file records a package checksum, the one the lock
    /// records).
    /// </summary>
    /// <param name="vendored">The vendored crates.</param>
    /// <param name="locked">The lock's entries of the set.</param>
    /// <param name="masters">The upstream packages whose crates are the masters.</param>
    /// <returns>The problems, and notes on where the crates come from.</returns>
    public static (IReadOnlyList<string> Problems, IReadOnlyList<string> Notes) CompareWithMasters(CrateSnapshot vendored, IReadOnlyList<CargoLockPackage> locked, CrateMasters masters)
    {
        ArgumentNullException.ThrowIfNull(vendored);
        ArgumentNullException.ThrowIfNull(locked);
        ArgumentNullException.ThrowIfNull(masters);
        var problems = new List<string>();
        var fromMasters = new Dictionary<string, int>(StringComparer.Ordinal);
        var fromCratesIo = new List<string>();
        foreach (var crate in vendored.Crates)
        {
            var source = masters.SourceOf(crate.Name);
            if (source != null)
            {
                var master = masters.Master(crate.Name, crate.Version);
                if (master == null)
                {
                    problems.Add($"{crate.Name} {crate.Version}: {source.Label} provides {crate.Name} {string.Join(" and ", masters.MasterVersions(crate.Name))}, so the crate is taken from it (its master), never from crates.io; run `LibraryChecker revendor`, which takes the master's version");
                }
                else if (!master.HasSameContentAs(crate))
                {
                    problems.Add($"{crate.Name} {crate.Version}: not identical to its master in {source.Label} (.cargo-checksum.json differs); a crate an upstream package provides is a byte-for-byte copy of the master - run `LibraryChecker revendor`");
                }
                else
                {
                    fromMasters.TryGetValue(source.Label, out var count);
                    fromMasters[source.Label] = count + 1;
                }

                continue;
            }

            var entry = locked.FirstOrDefault(p => p.Name == crate.Name && p.Version == crate.Version);
            if (entry == null)
            {
                continue;
            }

            if (string.IsNullOrEmpty(entry.Checksum) || string.IsNullOrEmpty(crate.PackageChecksum))
            {
                problems.Add($"{crate.Name} {crate.Version}: no upstream package provides it, so it must be as crates.io published it, but {(string.IsNullOrEmpty(entry.Checksum) ? "the lock records no crates.io checksum for it" : "its .cargo-checksum.json records no package checksum")}; run `LibraryChecker revendor`");
            }
            else
            {
                fromCratesIo.Add(crate.Name + " " + crate.Version);
            }
        }

        var notes = new List<string> { "masters: " + masters.Describe() };
        notes.AddRange(fromMasters.Select(m => $"{m.Value} identical to their masters in {m.Key}"));
        notes.Add($"{fromCratesIo.Count} as crates.io published them (no upstream package provides them){(fromCratesIo.Count == 0 ? string.Empty : ": " + string.Join(", ", fromCratesIo))}");
        return (problems, notes);
    }

    /// <summary>
    /// Asks git whether any file inside the three vendor folders (the WebGpu package's, the
    /// Graphics package's and the Animation package's), or the three crate sets' lock files, is
    /// ignored. An ignored file would be missing from a fresh clone, and cargo refuses to build
    /// from a vendored crate with a missing file. Passes with a note when git is not installed or
    /// this is not a git checkout.
    /// </summary>
    /// <param name="layout">The repository's folders.</param>
    public static CheckResult GitVisibility(RepositoryLayout layout)
    {
        ArgumentNullException.ThrowIfNull(layout);
        const string name = "Vendored crates: git ignores no vendored file";
        string output;
        try
        {
            var start = new ProcessStartInfo("git")
            {
                WorkingDirectory = layout.Root,
                RedirectStandardOutput = true,
                RedirectStandardError = true,
                UseShellExecute = false,
            };
            var paths = new[] { layout.Vendor, layout.CrateSetLock, layout.GraphicsVendor, layout.GraphicsCrateSetLock, layout.AnimationVendor, layout.AnimationCrateSetLock }.Where(p => File.Exists(p) || Directory.Exists(p)).Select(layout.Relative);
            foreach (var argument in new[] { "ls-files", "--others", "--ignored", "--exclude-standard", "--" }.Concat(paths))
            {
                start.ArgumentList.Add(argument);
            }

            using var process = Process.Start(start);
            output = process.StandardOutput.ReadToEnd();
            process.StandardError.ReadToEnd();
            process.WaitForExit();
            if (process.ExitCode != 0)
            {
                return new CheckResult(name, Array.Empty<string>(), new[] { "not checked: this folder is not a git checkout" });
            }
        }
        catch (Exception exception) when (exception is System.ComponentModel.Win32Exception or InvalidOperationException or IOException)
        {
            return new CheckResult(name, Array.Empty<string>(), new[] { "not checked: git is not installed" });
        }

        var ignored = output.Split('\n', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries);
        return new CheckResult(name, ignored.Select(f => $"{f} is ignored by git and would be missing from a clone; un-ignore it in the root .gitignore (its last lines un-ignore the vendor folders)"));
    }
}
