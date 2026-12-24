using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text.RegularExpressions;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.WebGpu.Tests;

/// <summary>
/// The rule that keeps graphics memory from staying behind (MAINTAINER-README.txt, GPU MEMORY IS
/// GIVEN BACK): in a browser a dropped <c>wgpu</c> object frees nothing, so every texture, buffer
/// and query set the three first-party crates make goes straight into an owner that frees it
/// (<c>GpuOwned</c>, or the graphics crate's <c>HeldTexture</c> and <c>HeldBuffer</c>). No device is
/// there to show it, so the crates' sources are read.
/// </summary>
public class GpuMemoryOwnershipTests
{
    /// <summary>The makers whose result goes to the caller, who owns it: file name and reason.</summary>
    private static readonly IReadOnlyDictionary<string, string> HandedToTheCaller = new Dictionary<string, string>(StringComparer.Ordinal)
    {
        ["atlas_upload.rs"] = "GlyphAtlas::create_texture returns a plain wgpu texture",
    };

    /// <summary>A call of the device that takes memory on the graphics card, with what is before it on its line.</summary>
    private static readonly Regex Maker = new Regex(@"(?m)^(?<before>.*?)(?:device|device\(\))\.create_(?:texture|buffer|buffer_init|query_set)\(&", RegexOptions.CultureInvariant);

    private static readonly Regex Binding = new Regex(@"^\s*let (?<name>\w+) = (?:\w+\.)?$", RegexOptions.CultureInvariant);

    /// <summary>The sources of the three crates, without their test files and test modules.</summary>
    private static IEnumerable<(string Name, string Text)> Sources()
    {
        var rust = RepositorySource.RustFolder();
        Assert.SkipWhen(rust == null, "The repository's sources are not beside this test.");
        var src = Path.GetFullPath(Path.Combine(rust, "..", ".."));
        foreach (var (project, crate) in new[]
        {
            ("CodeBrix.WebPlatform.WebGpu", "codebrix-webgpu"),
            ("CodeBrix.WebPlatform.WebGpu.Graphics", "codebrix-webgpu-graphics"),
            ("CodeBrix.WebPlatform.WebGpu.Animation", "codebrix-webgpu-animation"),
        })
        {
            foreach (var file in Directory.GetFiles(Path.Combine(src, project, "Rust", crate, "src"), "*.rs", SearchOption.AllDirectories))
            {
                var name = Path.GetFileName(file);
                if (!name.Contains("tests", StringComparison.Ordinal))
                {
                    yield return (name, File.ReadAllText(file).Split("#[cfg(test)]\nmod ")[0]);
                }
            }
        }
    }

    /// <summary>The lines of a source that make a resource nobody frees.</summary>
    private static IEnumerable<string> Unowned(string text)
    {
        foreach (Match maker in Maker.Matches(text))
        {
            var before = maker.Groups["before"].Value;
            if (before.TrimStart().StartsWith("//", StringComparison.Ordinal) || before.TrimEnd().EndsWith("GpuOwned::new(", StringComparison.Ordinal) || Regex.IsMatch(before, @"GpuOwned::new\((?:\w+\.)*$"))
            {
                continue;
            }

            // Bound to a name first: an owner takes that name over further down.
            var binding = Binding.Match(before);
            if (binding.Success && Regex.IsMatch(text.Substring(maker.Index), @"(?:GpuOwned|HeldTexture|HeldBuffer)::new\(" + Regex.Escape(binding.Groups["name"].Value) + @"\b"))
            {
                continue;
            }

            yield return maker.Value.Trim();
        }
    }

    [Fact]
    public void every_texture_buffer_and_query_set_the_crates_make_has_an_owner_that_frees_it()
    {
        //Arrange
        var sources = Sources().ToList();

        //Act
        var made = sources.Sum(s => Maker.Matches(s.Text).Count);
        var unowned = sources.Where(s => !HandedToTheCaller.ContainsKey(s.Name)).SelectMany(s => Unowned(s.Text).Select(line => s.Name + ": " + line)).ToList();

        //Assert
        made.Should().BeGreaterThan(0, "the crates make textures and buffers");
        unowned.Should().BeEmpty("a dropped wgpu object frees nothing in a browser: wrap it in GpuOwned (or HeldTexture, HeldBuffer)");
    }

    [Fact]
    public void a_resource_without_an_owner_is_found()
        => Unowned("    let map = self.device().create_texture(&wgpu::TextureDescriptor { label });\n    let view = map.create_view(&d);\n").Should().ContainSingle();

    [Fact]
    public void a_resource_wrapped_at_once_or_further_down_is_owned()
        => Unowned("    let a = GpuOwned::new(device.create_buffer(&d));\n    let map = context.device().create_texture(&d);\n    ShadowTexture { _texture: GpuOwned::new(map) }\n").Should().BeEmpty();
}
