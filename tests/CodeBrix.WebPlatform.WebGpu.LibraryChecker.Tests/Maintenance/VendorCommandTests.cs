using System;
using System.IO;
using System.Linq;
using CodeBrix.WebPlatform.WebGpu.LibraryChecker.Maintenance;
using CodeBrix.WebPlatform.WebGpu.LibraryChecker.Platform;
using CodeBrix.WebPlatform.WebGpu.LibraryChecker.Tests.Helpers;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.WebGpu.LibraryChecker.Tests.Maintenance;

public class VendorCommandTests
{
    [Fact]
    public void Packages_are_re_vendored_in_chain_order()
        => VendorCommand.Packages.Should().Equal("webgpu", "graphics", "animation");

    [Fact]
    public void Target_of_the_webgpu_package_keeps_private_copies_of_the_platform_s_crates()
    {
        //Arrange
        var layout = RepositoryUnderTest.Find();

        //Act
        var target = new VendorCommand(layout, null).Target("webgpu");

        //Assert
        target.CrateSet.Should().Be(layout.CrateSet);
        target.Vendor.Should().Be(layout.Vendor);
        target.KeepsPrivateCopies.Should().BeTrue("the repository is self-contained");
        target.Masters.Sources.Should().ContainSingle().Which.Label.Should().Be(PlatformRelease.MasterLabel);
    }

    [Theory]
    [InlineData("graphics")]
    [InlineData("animation")]
    public void Target_of_a_bundle_package_has_the_platform_then_the_webgpu_package_as_masters_and_vendors_only_its_own_crates(string package)
    {
        //Arrange
        var layout = RepositoryUnderTest.Find();

        //Act
        var target = new VendorCommand(layout, null).Target(package);

        //Assert
        target.KeepsPrivateCopies.Should().BeFalse("the Graphics and Animation bundles hold only what they add");
        target.Vendor.Should().Be(package == "graphics" ? layout.GraphicsVendor : layout.AnimationVendor);
        target.Masters.Sources.Select(s => s.Label).Should().Equal(PlatformRelease.MasterLabel, VendorCommand.WebGpuMasterLabel);
        target.Masters.Sources[1].Location.Should().Be(Path.GetFullPath(layout.Vendor));
        target.Masters.SourceOf("web-sys").Label.Should().Be(PlatformRelease.MasterLabel, "a crate the platform provides is the platform's, though the WebGpu package carries a copy");
        target.Masters.SourceOf("wgpu").Label.Should().Be(VendorCommand.WebGpuMasterLabel);
    }

    [Fact]
    public void Target_refuses_another_package_name()
    {
        //Arrange
        var command = new VendorCommand(RepositoryUnderTest.Find(), null);

        //Act
        Action act = () => command.Target("audio");

        //Assert
        act.Should().Throw<ArgumentException>().WithMessage("Unknown package 'audio' for revendor*");
    }

    [Theory]
    [InlineData("webgpu")]
    [InlineData("graphics")]
    [InlineData("animation")]
    public void Plan_of_the_repository_takes_from_crates_io_only_crates_no_upstream_package_provides(string package)
    {
        //Arrange
        var target = new VendorCommand(RepositoryUnderTest.Find(), null).Target(package);

        //Act
        var plan = new MasterRevendor(target, null).Plan();

        //Assert
        plan.Moving.Should().BeEmpty("each lock is resolved against its masters");
        plan.FromCratesIo.Should().NotBeEmpty();
        plan.FromCratesIo.Should().OnlyContain(p => !target.Masters.Provides(p.Name));
        plan.FromMasters.Should().NotBeEmpty();
    }
}
