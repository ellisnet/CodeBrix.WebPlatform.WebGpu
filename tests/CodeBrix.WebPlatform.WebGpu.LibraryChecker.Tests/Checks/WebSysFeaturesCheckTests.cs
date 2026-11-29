using System.Linq;
using CodeBrix.WebPlatform.WebGpu.LibraryChecker.Checks;
using CodeBrix.WebPlatform.WebGpu.LibraryChecker.Tests.Helpers;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.WebGpu.LibraryChecker.Tests.Checks;

public class WebSysFeaturesCheckTests
{
    private const string InlineManifest = """
        [package]
        name = "codebrix-webgpu"
        version = "1.0.0"

        [dependencies]
        web-sys = { version = "=0.3.107", features = ["Window", "Gamepad", "GamepadHapticActuator"] }
        wgpu = { version = "=30.0.2", default-features = false }
        """;

    private const string SectionManifest = """
        [package]
        name = "wgpu"
        version = "30.0.2"

        [target.'cfg(all(target_arch = "wasm32", not(target_os = "emscripten")))'.dependencies.web-sys]
        version = "0.3.104"
        features = [
            "HtmlCanvasElement",
            "OffscreenCanvas",
        ]
        optional = true

        [target.'cfg(all(target_arch = "wasm32", not(target_os = "emscripten")))'.dependencies.wgpu-core]
        version = "30.0.2"
        """;

    private static RepositoryLayout Repository(TempFolder folder, string webGpuManifest)
    {
        folder.Write("src/CodeBrix.WebPlatform.WebGpu/Rust/codebrix-webgpu/Cargo.toml", webGpuManifest);
        folder.Write("src/CodeBrix.WebPlatform.WebGpu/Rust/codebrix-webgpu/src/lib.rs", "//! A crate; a comment may name web_sys_unstable_apis.\npub fn f() {}\n");
        folder.Write("src/CodeBrix.WebPlatform.WebGpu.Graphics/Rust/codebrix-webgpu-graphics/Cargo.toml", "[package]\nname = \"codebrix-webgpu-graphics\"\n\n[dependencies]\ncodebrix-webgpu = \"=1.0.0\"\n");
        folder.Write("src/CodeBrix.WebPlatform.WebGpu/Rust/vendor/wgpu-30.0.2/Cargo.toml", SectionManifest);
        return new RepositoryLayout(folder.Path);
    }

    [Fact]
    public void ReadWebSysFeatures_reads_an_inline_table()
        => WebSysFeaturesCheck.ReadWebSysFeatures(InlineManifest).Should().Equal("Gamepad", "GamepadHapticActuator", "Window");

    [Fact]
    public void ReadWebSysFeatures_reads_a_target_section_over_several_lines()
        => WebSysFeaturesCheck.ReadWebSysFeatures(SectionManifest).Should().Equal("HtmlCanvasElement", "OffscreenCanvas");

    [Fact]
    public void ReadWebSysFeatures_is_null_for_a_manifest_without_web_sys()
        => WebSysFeaturesCheck.ReadWebSysFeatures("[package]\nname = \"x\"\n\n[dependencies]\nwgpu = \"=30.0.2\"\n").Should().BeNull();

    [Fact]
    public void Run_reports_the_released_features_each_crate_uses()
    {
        //Arrange
        using var folder = new TempFolder();
        var layout = Repository(folder, InlineManifest);

        //Act
        var result = WebSysFeaturesCheck.Run(layout, new[] { "Gamepad", "GamepadHapticActuator", "OffscreenCanvas" });

        //Assert
        result.Passed.Should().BeTrue();
        result.Notes.Should().Contain(n => n.StartsWith("codebrix-webgpu:") && n.Contains("released declarations reachable through 2: Gamepad, GamepadHapticActuator"));
        result.Notes.Should().Contain("codebrix-webgpu-graphics: names no web-sys dependency of its own");
        result.Notes.Should().Contain(n => n.StartsWith("wgpu-30.0.2 (vendored):") && n.Contains("through 1: OffscreenCanvas"));
        result.Notes.Should().Contain(n => n.Contains("no manifest") && n.StartsWith("codebrix-webgpu-animation"));
    }

    [Fact]
    public void Run_fails_where_a_crate_of_ours_uses_the_unstable_switch()
    {
        //Arrange
        using var folder = new TempFolder();
        var layout = Repository(folder, InlineManifest);
        folder.Write("src/CodeBrix.WebPlatform.WebGpu/Rust/codebrix-webgpu/src/rumble.rs", "#[cfg(web_sys_unstable_apis)]\npub fn g() {}\n");
        folder.Write("src/CodeBrix.WebPlatform.WebGpu/Rust/webgpu-crates/.cargo/config.toml", "[build]\nrustflags = [\"--cfg=web_sys_unstable_apis\"]\n");

        //Act
        var result = WebSysFeaturesCheck.Run(layout, new[] { "Gamepad" });

        //Assert
        result.Passed.Should().BeFalse();
        result.Problems.Should().HaveCount(2);
        result.Problems.Any(p => p.Contains("rumble.rs")).Should().BeTrue();
        result.Problems.Any(p => p.Contains("config.toml") && p.Contains("a crate set never sets it")).Should().BeTrue();
    }
}
