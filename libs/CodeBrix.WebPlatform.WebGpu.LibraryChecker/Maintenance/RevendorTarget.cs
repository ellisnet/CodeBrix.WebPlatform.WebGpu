using System;
using System.IO;
using CodeBrix.WebPlatform.WebGpu.LibraryChecker.Platform;

namespace CodeBrix.WebPlatform.WebGpu.LibraryChecker.Maintenance;

/// <summary>
/// One crate set to re-vendor: its manifest folder (Cargo.toml, src/, Cargo.lock), the vendor
/// folder it fills, the chain of upstream packages whose crates are its masters, and whether its
/// vendor folder keeps private copies of the master crates (byte for byte the masters) or holds
/// only the crates no upstream package provides.
/// </summary>
public sealed class RevendorTarget
{
    /// <summary>
    /// Creates a target.
    /// </summary>
    /// <param name="label">The package as messages name it ("WebGpu", "Graphics").</param>
    /// <param name="crateSet">The crate set's folder.</param>
    /// <param name="vendor">The vendor folder the set fills.</param>
    /// <param name="masters">The upstream packages, furthest upstream first.</param>
    /// <param name="keepsPrivateCopies">True when the vendor folder holds EVERY crate of the lock
    /// (the master crates as byte-for-byte copies, so that the repository is self-contained); false
    /// when it holds only the crates no upstream package provides (a bundle that holds only what it
    /// adds).</param>
    public RevendorTarget(string label, string crateSet, string vendor, CrateMasters masters, bool keepsPrivateCopies)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(label);
        ArgumentException.ThrowIfNullOrWhiteSpace(crateSet);
        ArgumentException.ThrowIfNullOrWhiteSpace(vendor);
        ArgumentNullException.ThrowIfNull(masters);
        Label = label;
        CrateSet = Path.GetFullPath(crateSet);
        Vendor = Path.GetFullPath(vendor);
        Masters = masters;
        KeepsPrivateCopies = keepsPrivateCopies;
    }

    /// <summary>The package as messages name it.</summary>
    public string Label { get; }

    /// <summary>The crate set's folder.</summary>
    public string CrateSet { get; }

    /// <summary>The crate set's manifest.</summary>
    public string Manifest => Path.Combine(CrateSet, "Cargo.toml");

    /// <summary>The crate set's lock file (the pins).</summary>
    public string LockFile => Path.Combine(CrateSet, "Cargo.lock");

    /// <summary>The vendor folder the set fills.</summary>
    public string Vendor { get; }

    /// <summary>The upstream packages whose crates are the masters, furthest upstream first.</summary>
    public CrateMasters Masters { get; }

    /// <summary>True when the vendor folder also holds byte-for-byte copies of the master crates.</summary>
    public bool KeepsPrivateCopies { get; }

    /// <inheritdoc />
    public override string ToString() => Label;
}
