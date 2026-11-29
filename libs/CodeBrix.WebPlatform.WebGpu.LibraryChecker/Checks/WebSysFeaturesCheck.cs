using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text.RegularExpressions;
using CodeBrix.WebPlatform.FrontendBuilder.Crates;

namespace CodeBrix.WebPlatform.WebGpu.LibraryChecker.Checks;

/// <summary>
/// The web-sys features this repository's crates use, against the platform's RELEASED features
/// (the web-sys cargo features whose binding files carry declarations the platform's patched
/// web-sys releases from the <c>--cfg=web_sys_unstable_apis</c> switch;
/// <see cref="PlatformCrates.ReleasedWebSysFeatures"/> of the referenced FrontendBuilder). It
/// REPORTS, per first-party crate and for every vendored crate that names web-sys features, which
/// released features are switched on - the ones whose released declarations a crate can reach -
/// and it FAILS only where one of our crates or crate sets mentions the switch itself: the
/// released declarations need no switch, and the switch would replace stable forms the crates
/// rely on.
/// </summary>
public static class WebSysFeaturesCheck
{
    /// <summary>The build switch that must never be set by our crates.</summary>
    public const string UnstableSwitch = "web_sys_unstable_apis";

    /// <summary>The name of the check.</summary>
    public const string Name = "First-party crates: the web-sys features they use, and which of them carry the platform's released declarations (and no crate of ours sets --cfg=web_sys_unstable_apis)";

    private static readonly Regex InlineWebSys = new Regex(@"^\s*web-sys\s*=\s*\{(?<body>.*)\}\s*(#.*)?$", RegexOptions.CultureInvariant);
    private static readonly Regex InlineFeatures = new Regex(@"features\s*=\s*\[(?<list>[^\]]*)\]", RegexOptions.CultureInvariant);
    private static readonly Regex WebSysSection = new Regex(@"^\s*\[(?<prefix>.*\.)?dependencies\.web-sys\]\s*(#.*)?$", RegexOptions.CultureInvariant);
    private static readonly Regex AnySection = new Regex(@"^\s*\[", RegexOptions.CultureInvariant);
    private static readonly Regex Quoted = new Regex(@"""(?<name>[^""]+)""", RegexOptions.CultureInvariant);

    /// <summary>Runs the check on this repository against the referenced platform's released features.</summary>
    /// <param name="layout">The repository's folders.</param>
    public static CheckResult Run(RepositoryLayout layout) => Run(layout, PlatformCrates.ReleasedWebSysFeatures);

    /// <summary>Runs the check against a given list of released features.</summary>
    /// <param name="layout">The repository's folders.</param>
    /// <param name="released">The web-sys features that carry released declarations.</param>
    public static CheckResult Run(RepositoryLayout layout, IReadOnlyCollection<string> released)
    {
        ArgumentNullException.ThrowIfNull(layout);
        ArgumentNullException.ThrowIfNull(released);
        var releasedSet = new HashSet<string>(released, StringComparer.Ordinal);
        var problems = new List<string>();
        var notes = new List<string>
        {
            $"the platform releases the additive declarations of {releasedSet.Count} web-sys features (PlatformCrates.ReleasedWebSysFeatures)",
        };

        var crates = new[]
        {
            (Name: FirstPartyCrateCheck.WebGpuCrateName, Folder: layout.FirstPartyCrate),
            (Name: FirstPartyCrateCheck.GraphicsCrateName, Folder: layout.GraphicsCrate),
            (Name: FirstPartyCrateCheck.AnimationCrateName, Folder: layout.AnimationCrate),
        };
        foreach (var (name, folder) in crates)
        {
            var manifest = Path.Combine(folder, "Cargo.toml");
            if (!File.Exists(manifest))
            {
                notes.Add($"{name}: no manifest at {layout.Relative(manifest)}");
                continue;
            }

            notes.Add(Describe(name, ReadWebSysFeatures(File.ReadAllText(manifest)), releasedSet));
        }

        foreach (var vendor in new[] { layout.Vendor, layout.GraphicsVendor, layout.AnimationVendor })
        {
            if (!Directory.Exists(vendor))
            {
                continue;
            }

            foreach (var crateFolder in Directory.GetDirectories(vendor).OrderBy(d => d, StringComparer.Ordinal))
            {
                var manifest = Path.Combine(crateFolder, "Cargo.toml");
                if (!File.Exists(manifest) || Path.GetFileName(crateFolder).StartsWith("web-sys-", StringComparison.Ordinal))
                {
                    continue;
                }

                var features = ReadWebSysFeatures(File.ReadAllText(manifest));
                if (features != null)
                {
                    notes.Add(Describe($"{Path.GetFileName(crateFolder)} (vendored)", features, releasedSet));
                }
            }
        }

        foreach (var (name, folder) in crates)
        {
            foreach (var file in SwitchMentions(folder))
            {
                problems.Add($"{layout.Relative(file)} ({name}) uses {UnstableSwitch}: never set it - the platform's web-sys already has every declaration that only adds (name its cargo feature), and the switch would replace stable forms this repository's crates rely on");
            }
        }

        foreach (var set in new[] { layout.CrateSet, layout.GraphicsCrateSet, layout.AnimationCrateSet })
        {
            foreach (var file in SwitchMentions(set))
            {
                problems.Add($"{layout.Relative(file)} uses {UnstableSwitch}: a crate set never sets it");
            }
        }

        return new CheckResult(Name, problems, notes);
    }

    /// <summary>
    /// The web-sys features a manifest switches on (every <c>web-sys</c> dependency table, inline
    /// or as a section, for any target, joined); null when it names no web-sys dependency.
    /// </summary>
    /// <param name="manifestText">A Cargo.toml's text.</param>
    public static IReadOnlyList<string> ReadWebSysFeatures(string manifestText)
    {
        ArgumentNullException.ThrowIfNull(manifestText);
        var lines = manifestText.Replace("\r\n", "\n").Split('\n');
        var found = false;
        var features = new SortedSet<string>(StringComparer.Ordinal);
        for (var i = 0; i < lines.Length; i++)
        {
            var inline = InlineWebSys.Match(lines[i]);
            if (inline.Success)
            {
                found = true;
                var list = InlineFeatures.Match(inline.Groups["body"].Value);
                if (list.Success)
                {
                    AddQuoted(list.Groups["list"].Value, features);
                }

                continue;
            }

            if (!WebSysSection.IsMatch(lines[i]))
            {
                continue;
            }

            found = true;
            for (var j = i + 1; j < lines.Length && !AnySection.IsMatch(lines[j]); j++)
            {
                var line = lines[j].TrimStart();
                if (!line.StartsWith("features", StringComparison.Ordinal))
                {
                    continue;
                }

                // features = [ ... ] on one line or over several.
                var text = line;
                while (!text.Contains(']') && j + 1 < lines.Length)
                {
                    j++;
                    text += "\n" + lines[j];
                }

                var open = text.IndexOf('[');
                var close = text.IndexOf(']');
                if (open >= 0 && close > open)
                {
                    AddQuoted(text.Substring(open + 1, close - open - 1), features);
                }
            }
        }

        return found ? features.ToList() : null;
    }

    private static void AddQuoted(string list, ISet<string> into)
    {
        foreach (Match m in Quoted.Matches(list))
        {
            into.Add(m.Groups["name"].Value);
        }
    }

    private static string Describe(string crate, IReadOnlyList<string> features, ISet<string> released)
    {
        if (features == null)
        {
            return $"{crate}: names no web-sys dependency of its own";
        }

        var used = features.Where(released.Contains).ToList();
        var all = features.Count == 0 ? "no features" : $"{features.Count} feature(s)";
        return used.Count == 0
            ? $"{crate}: web-sys with {all}, none of them with released declarations"
            : $"{crate}: web-sys with {all}; released declarations reachable through {used.Count}: {string.Join(", ", used)}";
    }

    /// <summary>
    /// The files under a folder (build output and lock files left out) that USE the switch: a Rust
    /// file with it on a line that is not a comment (a <c>cfg</c>), or a manifest or cargo
    /// configuration with it on a line that is not a comment (rustflags). A comment that names it
    /// is not a use.
    /// </summary>
    /// <param name="folder">The folder to search.</param>
    public static IEnumerable<string> SwitchMentions(string folder)
    {
        if (!Directory.Exists(folder))
        {
            yield break;
        }

        foreach (var file in Directory.EnumerateFiles(folder, "*", SearchOption.AllDirectories).OrderBy(f => f, StringComparer.Ordinal))
        {
            var relative = Path.GetRelativePath(folder, file).Replace('\\', '/');
            if (relative.StartsWith("target/", StringComparison.Ordinal) || relative.Contains("/target/", StringComparison.Ordinal) || relative.EndsWith("Cargo.lock", StringComparison.Ordinal))
            {
                continue;
            }

            var extension = Path.GetExtension(file);
            string comment;
            if (extension == ".rs")
            {
                comment = "//";
            }
            else if (extension == ".toml" || Path.GetFileName(file) == "config")
            {
                comment = "#";
            }
            else
            {
                continue;
            }

            var uses = File.ReadLines(file).Any(line => line.Contains(UnstableSwitch, StringComparison.Ordinal) && !line.TrimStart().StartsWith(comment, StringComparison.Ordinal));
            if (uses)
            {
                yield return file;
            }
        }
    }
}
