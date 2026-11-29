using System.Linq;
using CodeBrix.WebPlatform.WebGpu.LibraryChecker.Checks;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.WebGpu.LibraryChecker.Tests.Checks;

public class WebGpuNoticesCheckTests
{
    private static string Header => string.Join("\n", WebGpuNoticesCheck.RequiredWords) + "\n\n" + WebGpuNoticesCheck.UnicodeLicense;

    [Fact]
    public void Check_passes_for_a_header_with_every_text_entry_and_the_unicode_licence()
    {
        //Act
        var result = WebGpuNoticesCheck.Check(Header, "header.txt");

        //Assert
        result.Passed.Should().BeTrue(result.ToText());
    }

    [Fact]
    public void Check_fails_without_the_unicode_licence_text_for_harfrusts_tables()
    {
        //Act
        var result = WebGpuNoticesCheck.Check(string.Join("\n", WebGpuNoticesCheck.RequiredWords), "header.txt");

        //Assert
        result.Passed.Should().BeFalse();
        result.Problems.Single().Should().Contain("UNICODE LICENSE V3").And.Contain("harfrust");
    }

    [Fact]
    public void Check_accepts_the_licence_wrapped_differently()
    {
        //Act
        var result = WebGpuNoticesCheck.Check(Header.Replace("\n", "\n\n   ", System.StringComparison.Ordinal), "header.txt");

        //Assert
        result.Passed.Should().BeTrue(result.ToText());
    }

    [Fact]
    public void Check_names_each_missing_entry()
    {
        //Act
        var result = WebGpuNoticesCheck.Check(Header.Replace("stb_truetype", "somewhere", System.StringComparison.Ordinal), "header.txt");

        //Assert
        result.Problems.Single().Should().Contain("does not say \"stb_truetype\"");
    }

    [Fact]
    public void Check_fails_when_the_header_is_missing()
    {
        //Act
        var result = WebGpuNoticesCheck.Check(null, "header.txt");

        //Assert
        result.Problems.Single().Should().Contain("header.txt does not exist").And.Contain("hand-written");
    }
}
