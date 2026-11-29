using System;
using System.Collections.Generic;
using System.Linq;
using CodeBrix.RustTools.Projects;

namespace CodeBrix.WebPlatform.WebGpu.LibraryChecker.Maintenance;

/// <summary>
/// What a re-vendoring would take from where, read from a crate set's CURRENT Cargo.lock and its
/// masters (nothing is run): each crate an upstream package provides comes from that package (at
/// the master's version), every other crate from crates.io. A crate whose master carries another
/// version is listed apart: the re-vendoring takes the master's version, or stops when the
/// requirements do not allow it.
/// </summary>
public sealed class RevendorPlan
{
    private RevendorPlan(RevendorTarget target, IReadOnlyList<CargoLockPackage> fromMasters, IReadOnlyList<CargoLockPackage> moving, IReadOnlyList<CargoLockPackage> fromCratesIo)
    {
        Target = target;
        FromMasters = fromMasters;
        Moving = moving;
        FromCratesIo = fromCratesIo;
    }

    /// <summary>The crate set.</summary>
    public RevendorTarget Target { get; }

    /// <summary>The lock's crates whose master carries their version: copied from the master.</summary>
    public IReadOnlyList<CargoLockPackage> FromMasters { get; }

    /// <summary>The lock's crates an upstream package provides in other versions only: they move to the master's.</summary>
    public IReadOnlyList<CargoLockPackage> Moving { get; }

    /// <summary>The lock's crates no upstream package provides: fetched from crates.io.</summary>
    public IReadOnlyList<CargoLockPackage> FromCratesIo { get; }

    /// <summary>
    /// Reads the plan from a lock.
    /// </summary>
    /// <param name="target">The crate set and its masters.</param>
    /// <param name="lockFile">The set's current lock (empty when there is none).</param>
    public static RevendorPlan From(RevendorTarget target, CargoLockFile lockFile)
    {
        ArgumentNullException.ThrowIfNull(target);
        ArgumentNullException.ThrowIfNull(lockFile);
        var packages = lockFile.Packages.Where(p => !p.IsLocal).OrderBy(p => p.Name, StringComparer.Ordinal).ThenBy(p => p.Version, StringComparer.Ordinal).ToList();
        var masters = target.Masters;
        return new RevendorPlan(
            target,
            packages.Where(p => masters.Master(p.Name, p.Version) != null).ToList(),
            packages.Where(p => masters.Provides(p.Name) && masters.Master(p.Name, p.Version) == null).ToList(),
            packages.Where(p => !masters.Provides(p.Name)).ToList());
    }

    /// <summary>The plan as lines for the console.</summary>
    public IReadOnlyList<string> ToLines()
    {
        var masters = Target.Masters;
        var lines = new List<string> { $"[{Target.Label}] masters: {masters.Describe()}" };
        foreach (var group in FromMasters.GroupBy(p => masters.SourceOf(p.Name).Label))
        {
            lines.Add($"  from {group.Key} ({(Target.KeepsPrivateCopies ? "copied into the vendor folder" : "not vendored here")}): {group.Count()} ({string.Join(", ", group.Select(Show))})");
        }

        foreach (var package in Moving)
        {
            lines.Add($"  MOVES to its master's version: {Show(package)} -> {masters.SourceOf(package.Name).Label} carries {string.Join(" and ", masters.MasterVersions(package.Name))} (or the re-vendoring stops, if the requirements do not allow it)");
        }

        lines.Add($"  from crates.io (no upstream package provides them; the only crates downloaded): {FromCratesIo.Count}{(FromCratesIo.Count == 0 ? string.Empty : " (" + string.Join(", ", FromCratesIo.Select(Show)) + ")")}");
        lines.Add("  (as the lock stands now: a changed Cargo.toml can add or drop crates; `revendor` stops before downloading anything an upstream package provides)");
        return lines;
    }

    private static string Show(CargoLockPackage package) => package.Name + " " + package.Version;

    /// <inheritdoc />
    public override string ToString() => string.Join(Environment.NewLine, ToLines());
}
