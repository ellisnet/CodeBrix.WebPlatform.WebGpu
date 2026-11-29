using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text;
using CodeBrix.WebPlatform.FrontendBuilder.Crates;
using CodeBrix.WebPlatform.FrontendBuilder.SharedCrate;
using CodeBrix.WebPlatform.WebGpu.LibraryChecker.Checks;

namespace CodeBrix.WebPlatform.WebGpu.LibraryChecker.Platform;

/// <summary>
/// The CodeBrix.WebPlatform release this repository's crates are checked against: the
/// FrontendBuilder package this tool references, whose archive of the platform's crates is copied
/// beside the tool (<c>frontend-crates/platform-crates.zip</c>) and whose assembly embeds the
/// platform's Cargo.lock.
/// </summary>
public static class PlatformRelease
{
    /// <summary>
    /// The platform version: the version of the FrontendBuilder assembly this tool was built
    /// against (the family's date-stamp version, which is also the package version).
    /// </summary>
    public static string Version
    {
        get
        {
            var version = typeof(PlatformCrates).GetTypeInfo().Assembly.GetName().Version;
            return version == null ? string.Empty : version.ToString();
        }
    }

    /// <summary>The platform's crates archive beside this tool.</summary>
    public static string ArchivePath => PlatformCrates.GetArchivePath(AppContext.BaseDirectory);

    /// <summary>The platform's Cargo.lock, as the FrontendBuilder assembly carries it.</summary>
    public static string LockFileText => PlatformCrates.LockFileText;

    /// <summary>
    /// The platform's own shared crates, by name, each with the version of its manifest in the
    /// FrontendBuilder assembly this tool references: the shared crate (<c>codebrix-webplatform</c>,
    /// its <c>Cargo.toml</c>) and its browser-free types crate (<c>codebrix-webplatform-types</c>,
    /// <c>types/Cargo.toml</c>). They are not vendored: every frontend's cargo configuration patches
    /// these names to the frontend's own copy, so a first-party crate may name them by exact
    /// version (the version the FrontendBuilder of the Core pin carries).
    /// </summary>
    public static IReadOnlyDictionary<string, string> SharedCrateVersions
    {
        get
        {
            var versions = new Dictionary<string, string>(StringComparer.Ordinal);
            Add(versions, SharedRustCrate.CrateName, "Cargo.toml");
            Add(versions, SharedRustCrate.TypesCrateName, SharedRustCrate.TypesFolderName + "/Cargo.toml");
            return versions;
        }
    }

    /// <summary>
    /// Reads the platform's crates archive.
    /// </summary>
    /// <exception cref="FileNotFoundException">The archive is not beside the tool (the
    /// FrontendBuilder package was not restored, or the tool's output was copied without its
    /// frontend-crates folder).</exception>
    /// <exception cref="InvalidDataException">The archive cannot be read.</exception>
    public static CrateSnapshot LoadCrates() => CrateSnapshot.FromArchive(ExistingArchivePath());

    /// <summary>The platform as messages name it when its crates are masters.</summary>
    public static string MasterLabel => $"the platform (CodeBrix.WebPlatform {Version})";

    /// <summary>
    /// The platform's crates as the MASTER copies (THE MASTER-COPY RULE, <see cref="CrateMasters"/>):
    /// the platform is the furthest-upstream package of every CodeBrix.WebPlatform family package.
    /// </summary>
    /// <exception cref="FileNotFoundException">The archive is not beside the tool.</exception>
    /// <exception cref="InvalidDataException">The archive cannot be read.</exception>
    public static MasterSource LoadMaster()
        => MasterSource.FromArchive(MasterLabel, ExistingArchivePath());

    private static string ExistingArchivePath()
    {
        var path = ArchivePath;
        if (!File.Exists(path))
        {
            throw new FileNotFoundException($"The platform's crates archive '{path}' does not exist. The CodeBrix.WebPlatform.FrontendBuilder package copies it beside LibraryChecker when the tool is built; restore and build the tool again.", path);
        }

        return path;
    }

    private static void Add(Dictionary<string, string> versions, string name, string manifest)
    {
        var file = SharedRustCrate.Files.FirstOrDefault(f => f.RelativePath == manifest);
        var version = file == null ? null : FirstPartyCrateCheck.ReadPackageVersion(Encoding.UTF8.GetString(file.Content));
        if (version != null)
        {
            versions[name] = version;
        }
    }
}
