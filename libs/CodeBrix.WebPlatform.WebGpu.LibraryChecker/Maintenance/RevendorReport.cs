using System;
using System.Collections.Generic;
using System.Linq;

namespace CodeBrix.WebPlatform.WebGpu.LibraryChecker.Maintenance;

/// <summary>
/// What one re-vendoring did: each crate and where it came from, what was fetched from crates.io,
/// what changed in the vendor folder and whether the lock changed.
/// </summary>
/// <param name="Target">The crate set.</param>
/// <param name="Entries">Every crate of the new lock.</param>
/// <param name="Fetched">The crates downloaded from crates.io (none of them a crate an upstream package provides).</param>
/// <param name="Sync">What changed in the vendor folder.</param>
/// <param name="LockChanged">True when the crate set's Cargo.lock was rewritten.</param>
public sealed record RevendorReport(RevendorTarget Target, IReadOnlyList<RevendorEntry> Entries, IReadOnlyList<string> Fetched, VendorSync Sync, bool LockChanged)
{
    /// <summary>The report as lines for the console.</summary>
    public IReadOnlyList<string> ToLines()
    {
        var lines = new List<string>
        {
            $"[{Target.Label}] {Entries.Count} crates in the lock; the vendor folder holds {Entries.Count(e => e.Vendored)}"
                + (Target.KeepsPrivateCopies ? " (every crate, the masters as byte-for-byte copies)" : " (only the crates no upstream package provides)"),
        };
        foreach (var group in Entries.Where(e => e.Source != null).GroupBy(e => e.Source.Label))
        {
            lines.Add($"  from {group.Key}: {group.Count()} ({string.Join(", ", group)})");
        }

        lines.Add($"  from crates.io (no upstream package provides them): {Fetched.Count}{(Fetched.Count == 0 ? string.Empty : " (" + string.Join(", ", Fetched) + ")")}");
        lines.Add(Sync.NothingChanged
            ? $"  the vendor folder is unchanged ({Sync.Unchanged.Count} crate folders already identical)"
            : $"  the vendor folder: {Sync.Unchanged.Count} unchanged; replaced {List(Sync.Replaced)}; added {List(Sync.Added)}; removed {List(Sync.Removed)}");
        lines.Add(LockChanged ? "  the crate set's Cargo.lock was rewritten" : "  the crate set's Cargo.lock is unchanged");
        return lines;
    }

    private static string List(IReadOnlyList<string> folders) => folders.Count == 0 ? "none" : string.Join(", ", folders);

    /// <inheritdoc />
    public override string ToString() => string.Join(Environment.NewLine, ToLines());
}
