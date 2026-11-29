using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;

namespace CodeBrix.WebPlatform.WebGpu.LibraryChecker.Platform;

/// <summary>
/// THE MASTER-COPY RULE (the owner's, for every CodeBrix.WebPlatform.* repository): if package C
/// depends on package B, B's crates are the MASTER copies of those crates for C; and if B depends on
/// package A, A's copy of a crate A provides is the master for B and for C. So a crate's master is
/// the copy of the FURTHEST-UPSTREAM package that provides the crate's name. A repository's
/// re-vendoring takes every such crate from its master and fetches from crates.io only crates no
/// upstream package provides; its gate checks every vendored crate against its master where one
/// exists, and as crates.io published it only where none does. This is the chain of the upstream
/// packages, furthest upstream first.
/// </summary>
public sealed class CrateMasters
{
    /// <summary>
    /// Creates the chain.
    /// </summary>
    /// <param name="sources">The upstream packages, FURTHEST UPSTREAM FIRST (the platform first).</param>
    public CrateMasters(IEnumerable<MasterSource> sources)
    {
        ArgumentNullException.ThrowIfNull(sources);
        Sources = sources.ToList();
        if (Sources.Any(s => s == null))
        {
            throw new ArgumentException("A master source is null.", nameof(sources));
        }
    }

    /// <summary>The upstream packages, furthest upstream first.</summary>
    public IReadOnlyList<MasterSource> Sources { get; }

    /// <summary>
    /// The upstream package whose copy of a crate is the master: the first of <see cref="Sources"/>
    /// that provides the name (in any version), or <c>null</c> when no upstream package provides it
    /// (then, and only then, the crate comes from crates.io).
    /// </summary>
    /// <param name="name">The crate's name.</param>
    public MasterSource SourceOf(string name)
        => Sources.FirstOrDefault(s => s.Crates.Find(name).Count > 0);

    /// <summary>True when an upstream package provides the crate's name.</summary>
    /// <param name="name">The crate's name.</param>
    public bool Provides(string name) => SourceOf(name) != null;

    /// <summary>
    /// The master copy of a crate at a version: the copy of <see cref="SourceOf"/> at exactly that
    /// version, or <c>null</c> (no upstream package provides the name, or its master package carries
    /// it in other versions only).
    /// </summary>
    /// <param name="name">The crate's name.</param>
    /// <param name="version">The crate's version.</param>
    public SnapshotCrate Master(string name, string version)
        => SourceOf(name)?.Crates.Find(name).FirstOrDefault(c => string.Equals(c.Version, version, StringComparison.Ordinal));

    /// <summary>The versions the master package carries of a crate (empty when none provides it).</summary>
    /// <param name="name">The crate's name.</param>
    public IReadOnlyList<string> MasterVersions(string name)
        => SourceOf(name)?.Crates.Find(name).Select(c => c.Version).ToList() ?? (IReadOnlyList<string>)Array.Empty<string>();

    /// <summary>
    /// Every master crate: each crate name with the versions its master package carries (a name
    /// several packages provide is taken from the furthest upstream one only).
    /// </summary>
    public IReadOnlyList<(MasterSource Source, SnapshotCrate Crate)> All
    {
        get
        {
            var taken = new HashSet<string>(StringComparer.Ordinal);
            var all = new List<(MasterSource, SnapshotCrate)>();
            foreach (var source in Sources)
            {
                var names = source.Crates.Crates.Select(c => c.Name).Where(n => !taken.Contains(n)).ToHashSet(StringComparer.Ordinal);
                all.AddRange(source.Crates.Crates.Where(c => names.Contains(c.Name)).Select(c => (source, c)));
                taken.UnionWith(names);
            }

            return all;
        }
    }

    /// <summary>
    /// Writes every master crate, byte for byte, into a folder (one folder per crate, named as in
    /// its package).
    /// </summary>
    /// <param name="destination">The folder (created).</param>
    /// <returns>Each master crate with the folder it was written to.</returns>
    public IReadOnlyList<(MasterSource Source, SnapshotCrate Crate, string Folder)> Unpack(string destination)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(destination);
        Directory.CreateDirectory(destination);
        var unpacked = new List<(MasterSource, SnapshotCrate, string)>();
        foreach (var group in All.GroupBy(m => m.Source))
        {
            var written = group.Key.Extract(group.Select(m => m.Crate), destination);
            unpacked.AddRange(group.Select(m => (group.Key, m.Crate, written[m.Crate.Folder])));
        }

        return unpacked;
    }

    /// <summary>The chain as messages show it ("the platform (...) -> the WebGpu package").</summary>
    public string Describe() => Sources.Count == 0 ? "no upstream package" : string.Join(" -> ", Sources.Select(s => s.Label));

    /// <inheritdoc />
    public override string ToString() => Describe();
}
