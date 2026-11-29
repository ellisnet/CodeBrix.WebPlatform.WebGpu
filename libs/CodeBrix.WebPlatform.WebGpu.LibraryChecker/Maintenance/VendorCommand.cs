using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Threading;
using System.Threading.Tasks;
using CodeBrix.WebPlatform.WebGpu.LibraryChecker.Platform;

namespace CodeBrix.WebPlatform.WebGpu.LibraryChecker.Maintenance;

/// <summary>
/// <c>LibraryChecker revendor</c>: re-takes the vendored crates of the repository's three crate
/// sets under THE MASTER-COPY RULE (<see cref="CrateMasters"/>), walking the chain of packages:
/// <list type="bullet">
/// <item>the WebGpu package depends on the platform: its masters are the platform's crates (the
/// archive of the FrontendBuilder package this tool references); its vendor folder keeps private,
/// byte-for-byte copies of them (the repository is self-contained) and adds wgpu, glam, png,
/// zune-jpeg and what they bring;</item>
/// <item>the Graphics and the Animation packages depend on the WebGpu package (and so on the
/// platform): their masters are the platform's crates first, then the WebGpu package's (its vendor
/// folder, which its archive is written from); their vendor folders hold ONLY the crates no
/// upstream package provides (their bundles hold only what they add).</item>
/// </list>
/// Only crates no upstream package provides come from crates.io (<see cref="MasterRevendor"/> says
/// how). With no package named, the three are re-vendored in chain order - the WebGpu package
/// first, so that Graphics and Animation take its NEW crates as their masters.
/// <c>revendor --plan</c> shows what each would take from where, without running cargo.
/// </summary>
public sealed class VendorCommand
{
    /// <summary>The package names <c>revendor</c> takes, in chain order.</summary>
    public static readonly IReadOnlyList<string> Packages = new[] { "webgpu", "graphics", "animation" };

    private readonly RepositoryLayout _layout;
    private readonly TextWriter _output;

    /// <summary>
    /// Creates the command.
    /// </summary>
    /// <param name="layout">The repository's folders.</param>
    /// <param name="output">Where progress lines go.</param>
    public VendorCommand(RepositoryLayout layout, TextWriter output)
    {
        ArgumentNullException.ThrowIfNull(layout);
        _layout = layout;
        _output = output ?? TextWriter.Null;
    }

    /// <summary>The label of the WebGpu package when its crates are masters.</summary>
    public const string WebGpuMasterLabel = "the WebGpu package";

    /// <summary>The WebGpu package's masters: the platform's crates.</summary>
    public static CrateMasters PlatformMasters() => new CrateMasters(new[] { PlatformRelease.LoadMaster() });

    /// <summary>
    /// The Graphics and Animation packages' masters, furthest upstream first: the platform's crates,
    /// then the WebGpu package's (its vendor folder as it is NOW).
    /// </summary>
    /// <param name="layout">The repository's folders.</param>
    public static CrateMasters BundleMasters(RepositoryLayout layout)
    {
        ArgumentNullException.ThrowIfNull(layout);
        return new CrateMasters(new[] { PlatformRelease.LoadMaster(), MasterSource.FromDirectory(WebGpuMasterLabel, layout.Vendor) });
    }

    /// <summary>
    /// One package's crate set as a re-vendoring target (its masters read now).
    /// </summary>
    /// <param name="package">"webgpu", "graphics" or "animation".</param>
    /// <exception cref="ArgumentException">Another name.</exception>
    public RevendorTarget Target(string package) => package switch
    {
        "webgpu" => new RevendorTarget("WebGpu", _layout.CrateSet, _layout.Vendor, PlatformMasters(), keepsPrivateCopies: true),
        "graphics" => new RevendorTarget("Graphics", _layout.GraphicsCrateSet, _layout.GraphicsVendor, BundleMasters(_layout), keepsPrivateCopies: false),
        "animation" => new RevendorTarget("Animation", _layout.AnimationCrateSet, _layout.AnimationVendor, BundleMasters(_layout), keepsPrivateCopies: false),
        _ => throw new ArgumentException($"Unknown package '{package}' for revendor. Use one of: {string.Join(", ", Packages)} (or none, for all three in that order).", nameof(package)),
    };

    /// <summary>
    /// Writes what a re-vendoring would take from where (from the current locks; nothing is run).
    /// </summary>
    /// <param name="package">One package, or <c>null</c> for all three.</param>
    public void Plan(string package = null)
    {
        foreach (var name in Selected(package))
        {
            foreach (var line in new MasterRevendor(Target(name), _output).Plan().ToLines())
            {
                _output.WriteLine(line);
            }
        }
    }

    /// <summary>
    /// Re-vendors one crate set, or all three in chain order, replacing each vendor folder (only
    /// the crate folders that differ) and each set's Cargo.lock (only when it differs).
    /// </summary>
    /// <param name="package">One package, or <c>null</c> for all three.</param>
    /// <param name="update">True to let the crates no master provides move to their newest
    /// compatible versions; false (the default) keeps them at the lock's versions while they still
    /// meet the requirements.</param>
    /// <param name="cancellationToken">Stops cargo.</param>
    /// <exception cref="MaintenanceException">cargo failed, or a set needs a version of a master
    /// crate its master does not carry.</exception>
    public async Task VendorAsync(string package = null, bool update = false, CancellationToken cancellationToken = default)
    {
        foreach (var name in Selected(package))
        {
            // Read the masters only now: Graphics and Animation take the WebGpu package's crates
            // as re-vendored a moment ago.
            var target = Target(name);
            _output.WriteLine($"Re-vendoring the {target.Label} crate set: the masters are {target.Masters.Describe()}; only crates no upstream package provides come from crates.io ...");
            var report = await new MasterRevendor(target, _output).RunAsync(update, cancellationToken).ConfigureAwait(false);
            foreach (var line in report.ToLines())
            {
                _output.WriteLine(line);
            }
        }

        _output.WriteLine("Now run `LibraryChecker` (every check), read the licence files of every crate new to a set,");
        _output.WriteLine("regenerate the notices (`LibraryChecker notices --write`) and rebuild the solution.");
    }

    private static IReadOnlyList<string> Selected(string package)
    {
        if (package == null)
        {
            return Packages;
        }

        if (!Packages.Contains(package, StringComparer.Ordinal))
        {
            throw new ArgumentException($"Unknown package '{package}' for revendor. Use one of: {string.Join(", ", Packages)} (or none, for all three in that order).", nameof(package));
        }

        return new[] { package };
    }
}
