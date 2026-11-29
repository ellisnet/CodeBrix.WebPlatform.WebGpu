using System.Collections.Generic;

namespace CodeBrix.WebPlatform.WebGpu.LibraryChecker.Maintenance;

/// <summary>
/// What bringing a vendor folder in step changed, by crate folder name.
/// </summary>
/// <param name="Unchanged">Folders that were already identical to their source and were left untouched.</param>
/// <param name="Replaced">Folders that differed and were replaced by their source.</param>
/// <param name="Added">Folders that were missing and were copied in.</param>
/// <param name="Removed">Folders the set no longer needs, removed.</param>
public sealed record VendorSync(IReadOnlyList<string> Unchanged, IReadOnlyList<string> Replaced, IReadOnlyList<string> Added, IReadOnlyList<string> Removed)
{
    /// <summary>True when nothing in the vendor folder changed.</summary>
    public bool NothingChanged => Replaced.Count == 0 && Added.Count == 0 && Removed.Count == 0;
}
