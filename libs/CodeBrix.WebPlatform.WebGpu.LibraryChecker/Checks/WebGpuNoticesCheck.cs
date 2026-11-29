using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;

namespace CodeBrix.WebPlatform.WebGpu.LibraryChecker.Checks;

/// <summary>
/// The HAND-WRITTEN header of the WebGpu package's notices
/// (<c>src/CodeBrix.WebPlatform.WebGpu/Rust/notices/notices-header-WebGpuCrates.txt</c>, the
/// opening of the generated THIRD-PARTY-NOTICES-WebGpuCrates.txt), for the text crates the package
/// carries: harfrust's tables are generated from Unicode Character Database files, so the header
/// carries the Unicode License V3 text verbatim; it credits HarfBuzz (harfrust is its port), notes
/// read-fonts' Adobe Glyph List kept out of the build (its <c>agl</c> feature off), and credits the
/// font-rs and stb_truetype code ab_glyph_rasterizer names. Checked: the header exists, names those
/// entries, and carries the Unicode licence text.
/// </summary>
public static class WebGpuNoticesCheck
{
    /// <summary>The check's name.</summary>
    public const string Name = "Notices: the WebGpu package's notices header has the entries of its text crates (harfrust's Unicode data, HarfBuzz, read-fonts' Adobe Glyph List, ab_glyph_rasterizer's sources)";

    /// <summary>
    /// The Unicode licence (UNICODE LICENSE V3) that the header must carry verbatim for the Unicode
    /// data harfrust's compiled tables are generated from (the text the platform's unicode-ident
    /// crate carries as LICENSE-UNICODE; compared with the line breaks and runs of spaces made one
    /// space).
    /// </summary>
    public const string UnicodeLicense = """
        UNICODE LICENSE V3

        COPYRIGHT AND PERMISSION NOTICE

        Copyright © 1991-2023 Unicode, Inc.

        NOTICE TO USER: Carefully read the following legal agreement. BY
        DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING DATA FILES, AND/OR
        SOFTWARE, YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
        TERMS AND CONDITIONS OF THIS AGREEMENT. IF YOU DO NOT AGREE, DO NOT
        DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE THE DATA FILES OR SOFTWARE.

        Permission is hereby granted, free of charge, to any person obtaining a
        copy of data files and any associated documentation (the "Data Files") or
        software and any associated documentation (the "Software") to deal in the
        Data Files or Software without restriction, including without limitation
        the rights to use, copy, modify, merge, publish, distribute, and/or sell
        copies of the Data Files or Software, and to permit persons to whom the
        Data Files or Software are furnished to do so, provided that either (a)
        this copyright and permission notice appear with all copies of the Data
        Files or Software, or (b) this copyright and permission notice appear in
        associated Documentation.

        THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY
        KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
        MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
        THIRD PARTY RIGHTS.

        IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS NOTICE
        BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL DAMAGES,
        OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS,
        WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
        ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THE DATA
        FILES OR SOFTWARE.

        Except as contained in this notice, the name of a copyright holder shall
        not be used in advertising or otherwise to promote the sale, use or other
        dealings in these Data Files or Software without prior written
        authorization of the copyright holder.
        """;

    /// <summary>The words the header must hold: the text crates' entries.</summary>
    public static readonly IReadOnlyList<string> RequiredWords = new[]
    {
        "harfrust 0.15.0", "HarfBuzz", "read-fonts", "agl",
        "ab_glyph_rasterizer 0.1.10", "font-rs", "stb_truetype",
    };

    /// <summary>Runs the check on the repository's header.</summary>
    /// <param name="layout">The repository's folders.</param>
    public static CheckResult Run(RepositoryLayout layout)
    {
        ArgumentNullException.ThrowIfNull(layout);
        var header = File.Exists(layout.NoticesHeaderFile) ? File.ReadAllText(layout.NoticesHeaderFile, Encoding.UTF8) : null;
        return Check(header, layout.Relative(layout.NoticesHeaderFile));
    }

    /// <summary>Checks the header text.</summary>
    /// <param name="headerText">The header file, or <c>null</c> when it does not exist.</param>
    /// <param name="headerShown">Its path as the messages show it.</param>
    public static CheckResult Check(string headerText, string headerShown)
    {
        var problems = new List<string>();
        if (headerText == null)
        {
            problems.Add($"{headerShown} does not exist; it is hand-written - write it with the entries of the vendored crates that the generator cannot produce");
            return new CheckResult(Name, problems);
        }

        var flat = Flatten(headerText);
        foreach (var word in RequiredWords.Where(w => !flat.Contains(w, StringComparison.Ordinal)))
        {
            problems.Add($"{headerShown} does not say \"{word}\"; its TEXT paragraph lists harfrust (a port of HarfBuzz), read-fonts' Adobe Glyph List (its agl feature kept off), ab_glyph_rasterizer with the font-rs and stb_truetype code it names, and the Unicode data in harfrust's tables");
        }

        if (!flat.Contains(Flatten(UnicodeLicense), StringComparison.Ordinal))
        {
            problems.Add($"{headerShown} does not carry the Unicode licence (UNICODE LICENSE V3) verbatim for the Unicode data compiled into harfrust's tables; copy the text of the LICENSE-UNICODE file of the unicode-ident crate");
        }

        return new CheckResult(Name, problems);
    }

    private static string Flatten(string text) => Regex.Replace(text, @"\s+", " ").Trim();
}
