using System;
using System.Collections.Generic;
using System.IO;
using System.IO.Compression;
using System.Linq;

namespace CodeBrix.WebPlatform.WebGpu.LibraryChecker.Platform;

/// <summary>
/// The crates ONE upstream package provides, read from where that package keeps them: its crate
/// archive (the platform's <c>platform-crates.zip</c>, or the archive another family package copies
/// beside a program that references it) or, for a package built in the same repository, its vendor
/// folder (what its archive is written from). THE MASTER-COPY RULE: a crate an upstream package
/// provides is taken from that package, never from crates.io (see <see cref="CrateMasters"/>).
/// </summary>
public sealed class MasterSource
{
    private readonly string _archivePath;
    private readonly string _directory;

    private MasterSource(string label, CrateSnapshot crates, string archivePath, string directory)
    {
        Label = label;
        Crates = crates;
        _archivePath = archivePath;
        _directory = directory;
    }

    /// <summary>The package as messages name it (for example "the platform (CodeBrix.WebPlatform 1.0.332.623)").</summary>
    public string Label { get; }

    /// <summary>The crates the package provides.</summary>
    public CrateSnapshot Crates { get; }

    /// <summary>Where the crates are read from (the archive or the folder).</summary>
    public string Location => _archivePath ?? _directory;

    /// <summary>
    /// The crates of a package's crate archive (one name-version folder per crate at its top).
    /// </summary>
    /// <param name="label">The package as messages name it.</param>
    /// <param name="archivePath">The archive.</param>
    /// <exception cref="FileNotFoundException">The archive does not exist.</exception>
    /// <exception cref="InvalidDataException">The archive is not an archive of crates.</exception>
    public static MasterSource FromArchive(string label, string archivePath)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(label);
        return new MasterSource(label, CrateSnapshot.FromArchive(archivePath), Path.GetFullPath(archivePath), null);
    }

    /// <summary>
    /// The crates of a vendor folder (one name-version folder per crate).
    /// </summary>
    /// <param name="label">The package as messages name it.</param>
    /// <param name="directory">The vendor folder.</param>
    /// <exception cref="DirectoryNotFoundException">The folder does not exist.</exception>
    /// <exception cref="InvalidDataException">A folder in it is not a vendored crate.</exception>
    public static MasterSource FromDirectory(string label, string directory)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(label);
        return new MasterSource(label, CrateSnapshot.FromDirectory(directory), null, Path.GetFullPath(directory));
    }

    /// <summary>
    /// Writes crates of this package, byte for byte, into a folder: each crate's folder, with the
    /// name it has in the package, under <paramref name="destination"/>.
    /// </summary>
    /// <param name="crates">Crates of <see cref="Crates"/>.</param>
    /// <param name="destination">The folder to write into (created).</param>
    /// <returns>The written folder of each crate, by the crate's folder name.</returns>
    /// <exception cref="ArgumentException">A crate is not one of this package's.</exception>
    public IReadOnlyDictionary<string, string> Extract(IEnumerable<SnapshotCrate> crates, string destination)
    {
        ArgumentNullException.ThrowIfNull(crates);
        ArgumentException.ThrowIfNullOrWhiteSpace(destination);
        var folders = new SortedSet<string>(StringComparer.Ordinal);
        foreach (var crate in crates)
        {
            if (!Crates.Crates.Any(c => string.Equals(c.Folder, crate.Folder, StringComparison.Ordinal)))
            {
                throw new ArgumentException($"{crate} ({crate.Folder}) is not a crate of {Label}.", nameof(crates));
            }

            folders.Add(crate.Folder);
        }

        Directory.CreateDirectory(destination);
        var written = new Dictionary<string, string>(StringComparer.Ordinal);
        if (_directory != null)
        {
            foreach (var folder in folders)
            {
                var target = Path.Combine(destination, folder);
                CopyFolder(Path.Combine(_directory, folder), target);
                written[folder] = target;
            }

            return written;
        }

        using var archive = ZipFile.OpenRead(_archivePath);
        foreach (var entry in archive.Entries)
        {
            var path = entry.FullName.Replace('\\', '/');
            var slash = path.IndexOf('/');
            if (slash <= 0 || path.EndsWith('/') || !folders.Contains(path.Substring(0, slash)))
            {
                continue;
            }

            var target = Path.Combine(destination, path.Replace('/', Path.DirectorySeparatorChar));
            Directory.CreateDirectory(Path.GetDirectoryName(target));
            entry.ExtractToFile(target, overwrite: true);
        }

        foreach (var folder in folders)
        {
            written[folder] = Path.Combine(destination, folder);
        }

        return written;
    }

    /// <inheritdoc />
    public override string ToString() => Label;

    internal static void CopyFolder(string source, string destination)
    {
        Directory.CreateDirectory(destination);
        foreach (var file in Directory.EnumerateFiles(source, "*", SearchOption.AllDirectories))
        {
            var target = Path.Combine(destination, Path.GetRelativePath(source, file));
            Directory.CreateDirectory(Path.GetDirectoryName(target));
            File.Copy(file, target, overwrite: true);
        }
    }
}
