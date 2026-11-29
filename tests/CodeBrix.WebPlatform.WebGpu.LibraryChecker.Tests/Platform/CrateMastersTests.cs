using System.IO;
using System.IO.Compression;
using System.Linq;
using CodeBrix.WebPlatform.WebGpu.LibraryChecker.Maintenance;
using CodeBrix.WebPlatform.WebGpu.LibraryChecker.Platform;
using CodeBrix.WebPlatform.WebGpu.LibraryChecker.Tests.Helpers;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.WebGpu.LibraryChecker.Tests.Platform;

public class CrateMastersTests
{
    /// <summary>
    /// A two-package chain: the platform (an archive) provides alpha 1.0.0 and two versions of
    /// windows-sys; a package downstream of it (a folder) carries its own copy of alpha - with other
    /// content - and beta 2.0.0.
    /// </summary>
    private static CrateMasters Chain(TempFolder folder)
    {
        folder.WriteCrate("platform", "alpha", "1.0.0", "pub fn platform() {}");
        folder.WriteCrate("platform", "windows-sys", "0.52.0");
        folder.WriteCrate("platform", "windows-sys", "0.61.2");
        ZipFile.CreateFromDirectory(folder.Full("platform"), folder.Full("platform-crates.zip"));
        folder.WriteCrate("downstream", "alpha", "1.0.0", "pub fn downstream_copy() {}");
        folder.WriteCrate("downstream", "beta", "2.0.0");
        return new CrateMasters(new[]
        {
            MasterSource.FromArchive("the platform", folder.Full("platform-crates.zip")),
            MasterSource.FromDirectory("the downstream package", folder.Full("downstream")),
        });
    }

    [Fact]
    public void SourceOf_is_the_furthest_upstream_package_that_provides_the_name()
    {
        //Arrange
        using var folder = new TempFolder();
        var masters = Chain(folder);

        //Act
        var alpha = masters.SourceOf("alpha");
        var beta = masters.SourceOf("beta");
        var gamma = masters.SourceOf("gamma");

        //Assert
        alpha.Label.Should().Be("the platform", "the platform is further upstream than the package that also carries a copy");
        beta.Label.Should().Be("the downstream package");
        gamma.Should().BeNull("no upstream package provides it: it comes from crates.io");
        masters.Provides("windows-sys").Should().BeTrue();
        masters.MasterVersions("windows-sys").Should().Equal("0.52.0", "0.61.2");
        masters.Master("alpha", "1.0.0").Should().NotBeNull();
        masters.Master("alpha", "1.1.0").Should().BeNull("the master carries 1.0.0 only");
        masters.Describe().Should().Be("the platform -> the downstream package");
    }

    [Fact]
    public void All_takes_each_name_from_its_master_only()
    {
        //Arrange
        using var folder = new TempFolder();
        var masters = Chain(folder);

        //Act
        var all = masters.All.Select(m => $"{m.Crate} from {m.Source.Label}").ToList();

        //Assert
        all.Should().BeEquivalentTo(new[]
        {
            "alpha 1.0.0 from the platform",
            "windows-sys 0.52.0 from the platform",
            "windows-sys 0.61.2 from the platform",
            "beta 2.0.0 from the downstream package",
        });
    }

    [Fact]
    public void Unpack_writes_every_master_byte_for_byte_from_an_archive_and_from_a_folder()
    {
        //Arrange
        using var folder = new TempFolder();
        var masters = Chain(folder);

        //Act
        var unpacked = masters.Unpack(folder.Full("unpacked"));

        //Assert
        unpacked.Should().HaveCount(4);
        MasterRevendor.SameFolder(folder.Full("unpacked/alpha-1.0.0"), folder.Full("platform/alpha-1.0.0")).Should().BeTrue("alpha is the platform's copy");
        MasterRevendor.SameFolder(folder.Full("unpacked/alpha-1.0.0"), folder.Full("downstream/alpha-1.0.0")).Should().BeFalse();
        MasterRevendor.SameFolder(folder.Full("unpacked/beta-2.0.0"), folder.Full("downstream/beta-2.0.0")).Should().BeTrue();
        MasterRevendor.SameFolder(folder.Full("unpacked/windows-sys-0.61.2"), folder.Full("platform/windows-sys-0.61.2")).Should().BeTrue();
        Directory.GetDirectories(folder.Full("unpacked")).Should().HaveCount(4);
    }
}
