using CodeBrix.WebPlatform.WebGpu.LibraryChecker.Platform;

namespace CodeBrix.WebPlatform.WebGpu.LibraryChecker.Maintenance;

/// <summary>
/// One crate of a re-vendored lock: where it comes from and whether the vendor folder holds it.
/// </summary>
/// <param name="Name">The crate's name.</param>
/// <param name="Version">The crate's version.</param>
/// <param name="Source">The upstream package whose copy is the master, or <c>null</c> when no upstream
/// package provides the crate (it comes from crates.io).</param>
/// <param name="Vendored">True when the vendor folder holds the crate.</param>
public sealed record RevendorEntry(string Name, string Version, MasterSource Source, bool Vendored)
{
    /// <summary>The crate's folder in the vendor folder (<c>name-version</c>).</summary>
    public string FolderName => Name + "-" + Version;

    /// <summary>Where the crate comes from, in words.</summary>
    public string Origin => Source == null ? "crates.io" : Source.Label;

    /// <inheritdoc />
    public override string ToString() => $"{Name} {Version}";
}
