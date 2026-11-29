using System;
using System.IO;
using System.Linq;
using CodeBrix.RustTools.Projects;
using CodeBrix.WebPlatform.WebGpu.LibraryChecker.Checks;
using CodeBrix.WebPlatform.WebGpu.LibraryChecker.Platform;
using CodeBrix.WebPlatform.WebGpu.LibraryChecker.Tests.Helpers;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.WebGpu.LibraryChecker.Tests.Checks;

public class VendorCheckTests
{
    private const string Vendor = "src/CodeBrix.WebPlatform.WebGpu/Rust/vendor";

    private static string LockEntry(string name, string version, bool registry = true)
        => $"[[package]]\nname = \"{name}\"\nversion = \"{version}\"\n"
            + (registry ? $"source = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"{TempFolder.Sha256(name + version)}\"\n" : string.Empty)
            + "\n";

    private static CargoLockFile Lock(params string[] entries) => CargoLockFile.Parse("version = 4\n\n" + string.Concat(entries));

    private static readonly CrateMasters NoMasters = new CrateMasters(Array.Empty<MasterSource>());

    /// <summary>The platform as the master of web-sys 0.3.107, whose copy is PATCHED (its source differs from what crates.io published; its package checksum is crates.io's).</summary>
    private static CrateMasters PatchedPlatform(TempFolder folder)
    {
        folder.WriteCrate("platform", "web-sys", "0.3.107", "pub fn patched() {}");
        return new CrateMasters(new[] { MasterSource.FromDirectory("the platform", folder.Full("platform")) });
    }

    [Fact]
    public void Crates_passes_for_an_untouched_folder_that_holds_exactly_the_set()
    {
        //Arrange
        using var folder = new TempFolder();
        folder.WriteCrate(Vendor, "wgpu", "30.0.2");
        folder.WriteCrate(Vendor, "arrayvec", "0.7.8");
        var set = VendoredSet.FromLock(Lock(LockEntry("codebrix-webplatform-webgpu-crates", "0.0.0", registry: false), LockEntry("wgpu", "30.0.2"), LockEntry("arrayvec", "0.7.8")));

        //Act
        var result = VendorCheck.Crates(new RepositoryLayout(folder.Path), set, NoMasters);

        //Assert
        result.Passed.Should().BeTrue(result.ToText());
        result.Notes.First().Should().StartWith("2 crates, 4 files hashed");
        result.Notes.Should().Contain("2 as crates.io published them (no upstream package provides them): arrayvec 0.7.8, wgpu 30.0.2");
        set.Packages.Should().HaveCount(2, "the crate set itself is not vendored");
    }

    [Fact]
    public void Crates_fails_for_a_missing_an_unexpected_and_an_edited_crate()
    {
        //Arrange
        using var folder = new TempFolder();
        folder.WriteCrate(Vendor, "wgpu", "30.0.2");
        folder.WriteCrate(Vendor, "extra", "1.0.0");
        var wgpu = folder.Full(Vendor + "/wgpu-30.0.2");
        File.AppendAllText(Path.Combine(wgpu, "src", "lib.rs"), "// edited");
        File.WriteAllText(Path.Combine(wgpu, "NOTES.txt"), "a note");
        var set = VendoredSet.FromLock(Lock(LockEntry("wgpu", "30.0.2"), LockEntry("arrayvec", "0.7.8")));

        //Act
        var result = VendorCheck.Crates(new RepositoryLayout(folder.Path), set, NoMasters);

        //Assert
        result.Problems.Should().HaveCount(4);
        result.Problems.Should().Contain(p => p.StartsWith("arrayvec v0.7.8 is in Cargo.lock but not in the vendor folder") && p.EndsWith("run `LibraryChecker revendor webgpu`"));
        result.Problems.Should().Contain(p => p.StartsWith("extra v1.0.0 (extra-1.0.0) is in the vendor folder but not in Cargo.lock"));
        result.Problems.Should().Contain(p => p.StartsWith("wgpu v30.0.2: src/lib.rs does not match its recorded checksum") && p.Contains("never edited"));
        result.Problems.Should().Contain(p => p.StartsWith("wgpu v30.0.2: NOTES.txt is not recorded"));
    }

    [Fact]
    public void GraphicsCrates_passes_for_the_graphics_packages_own_crates_and_names_its_check()
    {
        //Arrange
        using var folder = new TempFolder();
        folder.WriteCrate("src/CodeBrix.WebPlatform.WebGpu.Graphics/Rust/vendor", "gltf", "1.4.1");
        var set = VendoredSet.FromPackages("own crates", "the Graphics crate set's own", Lock(LockEntry("gltf", "1.4.1")).Packages);

        //Act
        var result = VendorCheck.GraphicsCrates(new RepositoryLayout(folder.Path), set, NoMasters);

        //Assert
        result.Passed.Should().BeTrue(result.ToText());
        result.Name.Should().Be("Vendored crates: the Graphics package's crates are untouched, exactly the Graphics crate set's own crates, as crates.io published them (no upstream package provides them)");
    }

    [Fact]
    public void GraphicsCrates_fails_for_a_missing_and_an_edited_crate_and_points_at_the_gltf_notes()
    {
        //Arrange
        using var folder = new TempFolder();
        var gltf = folder.WriteCrate("src/CodeBrix.WebPlatform.WebGpu.Graphics/Rust/vendor", "gltf", "1.4.1");
        File.AppendAllText(Path.Combine(gltf, "src", "lib.rs"), "// edited");
        var set = VendoredSet.FromPackages("own crates", "the Graphics crate set's own", Lock(LockEntry("gltf", "1.4.1"), LockEntry("inflections", "1.1.1")).Packages);

        //Act
        var result = VendorCheck.GraphicsCrates(new RepositoryLayout(folder.Path), set, NoMasters);

        //Assert
        result.Problems.Should().HaveCount(2);
        result.Problems.Should().Contain(p => p.StartsWith("inflections v1.1.1 is in Cargo.lock but not in the vendor folder") && p.EndsWith("re-vendor the Graphics crate set (`LibraryChecker revendor graphics`, src/CodeBrix.WebPlatform.WebGpu.Graphics/Rust/vendoring/gltf/UPGRADE-README.txt)"));
        result.Problems.Should().Contain(p => p.StartsWith("gltf v1.4.1: src/lib.rs does not match its recorded checksum") && p.Contains("never edited"));
    }

    [Fact]
    public void Crates_accepts_a_copy_identical_to_its_master_even_when_the_master_differs_from_crates_io()
    {
        //Arrange
        using var folder = new TempFolder();
        var masters = PatchedPlatform(folder);
        folder.WriteCrate(Vendor, "web-sys", "0.3.107", "pub fn patched() {}");
        folder.WriteCrate(Vendor, "wgpu", "30.0.2");
        var set = VendoredSet.FromLock(Lock(LockEntry("web-sys", "0.3.107"), LockEntry("wgpu", "30.0.2")));

        //Act
        var result = VendorCheck.Crates(new RepositoryLayout(folder.Path), set, masters);

        //Assert
        result.Passed.Should().BeTrue(result.ToText());
        result.Notes.Should().Contain("1 identical to their masters in the platform");
        result.Notes.Should().Contain("1 as crates.io published them (no upstream package provides them): wgpu 30.0.2");
    }

    [Fact]
    public void Crates_refuses_a_crates_io_copy_of_a_crate_whose_master_is_patched()
    {
        //Arrange
        using var folder = new TempFolder();
        var masters = PatchedPlatform(folder);
        folder.WriteCrate(Vendor, "web-sys", "0.3.107", "pub fn as_published() {}");
        var set = VendoredSet.FromLock(Lock(LockEntry("web-sys", "0.3.107")));

        //Act
        var result = VendorCheck.Crates(new RepositoryLayout(folder.Path), set, masters);

        //Assert
        result.Problems.Should().ContainSingle().Which.Should().StartWith("web-sys 0.3.107: not identical to its master in the platform");
    }

    [Fact]
    public void Crates_refuses_a_version_of_a_master_crate_that_the_master_does_not_carry()
    {
        //Arrange
        using var folder = new TempFolder();
        var masters = PatchedPlatform(folder);
        folder.WriteCrate(Vendor, "web-sys", "0.3.108");
        var set = VendoredSet.FromLock(Lock(LockEntry("web-sys", "0.3.108")));

        //Act
        var result = VendorCheck.Crates(new RepositoryLayout(folder.Path), set, masters);

        //Assert
        result.Problems.Should().ContainSingle().Which.Should().Be("web-sys 0.3.108: the platform provides web-sys 0.3.107, so the crate is taken from it (its master), never from crates.io; run `LibraryChecker revendor`, which takes the master's version");
    }

    [Fact]
    public void AnimationCrates_requires_the_crates_io_checksum_of_an_own_crate()
    {
        //Arrange
        using var folder = new TempFolder();
        folder.WriteCrate("src/CodeBrix.WebPlatform.WebGpu.Animation/Rust/vendor", "kurbo", "0.13.1");
        var set = VendoredSet.FromPackages("own crates", "the Animation crate set's own", Lock("[[package]]\nname = \"kurbo\"\nversion = \"0.13.1\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n\n").Packages);

        //Act
        var result = VendorCheck.AnimationCrates(new RepositoryLayout(folder.Path), set, NoMasters);

        //Assert
        result.Problems.Should().ContainSingle().Which.Should().StartWith("kurbo 0.13.1: no upstream package provides it, so it must be as crates.io published it, but the lock records no crates.io checksum for it");
    }
}
