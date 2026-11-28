using System.Linq;
using System.Text;
using CodeBrix.WebPlatform.FrontendBuilder.SharedCrate;
using CodeBrix.WebPlatform.WebGpu.LibraryChecker.Checks;
using CodeBrix.WebPlatform.WebGpu.LibraryChecker.Platform;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.WebGpu.LibraryChecker.Tests.Platform;

public class PlatformReleaseTests
{
    [Fact]
    public void SharedCrateVersions_names_the_types_crate_at_the_version_of_its_manifest_in_the_FrontendBuilder()
    {
        //Arrange
        var manifest = SharedRustCrate.Files.Single(f => f.RelativePath == SharedRustCrate.TypesFolderName + "/Cargo.toml");

        //Act
        var versions = PlatformRelease.SharedCrateVersions;

        //Assert
        versions[SharedRustCrate.TypesCrateName].Should().Be(FirstPartyCrateCheck.ReadPackageVersion(Encoding.UTF8.GetString(manifest.Content)));
        versions[SharedRustCrate.TypesCrateName].Should().MatchRegex(@"^\d+\.\d+\.\d+$");
    }

    [Fact]
    public void SharedCrateVersions_names_the_shared_crate_at_the_version_of_its_manifest_in_the_FrontendBuilder()
    {
        //Arrange
        var manifest = SharedRustCrate.Files.Single(f => f.RelativePath == "Cargo.toml");

        //Act
        var versions = PlatformRelease.SharedCrateVersions;

        //Assert
        versions[SharedRustCrate.CrateName].Should().Be(FirstPartyCrateCheck.ReadPackageVersion(Encoding.UTF8.GetString(manifest.Content)));
        versions.Keys.Should().BeEquivalentTo(new[] { SharedRustCrate.CrateName, SharedRustCrate.TypesCrateName });
    }
}
