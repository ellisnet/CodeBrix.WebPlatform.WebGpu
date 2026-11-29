================================================================================
UPGRADE NOTES: harfrust (text in the WebGpu package's crate set)
================================================================================

Read the generic procedure, UPGRADING A VENDORED LIBRARY in the
MAINTAINER-README.txt at the repository root, and the wgpu notes beside this
folder (../wgpu/UPGRADE-README.txt: how the crate set's lock is resolved
against its masters), first. This file holds what is particular to harfrust.

WHERE IT COMES FROM
-------------------
The `harfrust` crate (https://crates.io/crates/harfrust: text shaping, a Rust
port of HarfBuzz, and glyph outlines through its own font reader) and what it
brings that the platform does not carry: `read-fonts` and `font-types` of the
Fontations project (yoke, zerofrom, stable_deref_trait, synstructure and the
derive crates it also brings are the platform's, copied from the platform as
their master). harfrust is "MIT"; read-fonts and font-types are "MIT OR
Apache-2.0" (Apache-2.0 is used). harfrust was approved by the owner BY NAME
AT 0.15.0 - not a later version, because 0.15.0 shares read-fonts 0.46 with
the crates the Animation package's SVG-text and Lottie code brings (skrifa
0.49); read-fonts 0.46.0 and font-types 0.12.7 were approved by name with it.
A newer harfrust is a new approval. They are in ../../vendor exactly as
crates.io published them, never patched.

THEY LIVE IN THE WebGpu PACKAGE'S SET (the owner's ruling: fonts and text are
in the WebGpu core package). The crates came here from the Animation
package's crate set, byte for byte the same crates.io copies. The Animation
crate set still NAMES harfrust (its crate uses it), but under the master-copy
rule (MAINTAINER-README, VENDORED SNAPSHOTS) its lock takes harfrust,
read-fonts and font-types from this package, and its vendor folder holds none
of them. A frontend gets one copy.

WHAT IS PINNED
--------------
../../webgpu-crates/Cargo.toml names `harfrust = "=0.15.0"` with its
default features (`std`): NOT `icu` (harfrust carries its own Unicode tables,
and its ICU versions would clash with the platform's), NOT `libm` (it would
bring core_maths and spin), NOT `tracing`. read-fonts and font-types come with
harfrust's own settings; read-fonts' `agl` feature stays OFF. The first-party
crates codebrix-webgpu and codebrix-webgpu-animation name the same version
exactly.

THINGS TO WATCH
---------------
  - THE UNICODE DATA. harfrust's tables (src/unicode/ucd_table.rs,
    emoji_table.rs, src/ot/shaper/*_table.rs, arabic_pua.rs) are generated
    from Unicode Character Database files, and their headers quote the data
    files' own copyright lines and point to unicode.org's terms. The notices
    header (../../notices/notices-header-WebGpuCrates.txt, TEXT) carries the
    Unicode License V3 text for them, and the gate demands it
    (WebGpuNoticesCheck). On an upgrade, read the new tables' headers again
    (the Unicode version and the copyright line) and keep that paragraph
    true.
  - THE ADOBE GLYPH LIST. read-fonts carries data/glyphlist.txt and
    data/zapfdingbats.txt ("Copyright 2002-2019 Adobe", BSD-3-Clause) and a
    table generated from them, compiled only with read-fonts' `agl` feature.
    Keep that feature OFF; if it is ever turned on, the Adobe notice must be
    added to the notices header.
  - HARFBUZZ. harfrust's README calls it a port of HarfBuzz, "licensed under
    the Old MIT"; HarfBuzz's own COPYING is not in the crate. The notices
    header lists it as a credit.
  - FONTS ARE NEVER IN A CRATE. The crates' own tests read fonts from the test
    projects (tests/CodeBrix.WebPlatform.WebGpu.Tests/Fonts and
    tests/CodeBrix.WebPlatform.WebGpu.Animation.Tests/Fonts, OFL fonts with
    their OFL.txt); nothing font-shaped may go into a first-party crate or a
    vendor folder. harfrust's own tests need fonts that are not in the
    published crate; they are never run from the vendored copy.
  - THE .wasm COST. Shaping adds about 800 KB raw (about 300 KB with gzip) to
    an application's WebAssembly file: the shaping tables for every script
    come with harfrust, and no feature removes them. They are compiled in only
    when the application shapes text (codebrix-webgpu's shape_text,
    measure_text or GlyphAtlas::layout_text, or the Animation crate's text);
    reading a font and rasterising a glyph alone do not need them. Measure
    again on an upgrade (the GraphicsDemo "animation" application's .wasm).
  - THE API USED. codebrix-webgpu (src/text/) and codebrix-webgpu-animation
    (src/text/) use harfrust's ShaperFont, Buffer, ShapePlan, Feature,
    harfrust::shape and its re-exported font model (harfrust::font: charmap,
    metrics, names, glyph metrics, outline_glyphs with DrawOptions and a
    PathSink). After an upgrade, run both crates' unit tests (WebGpu.Tests and
    Animation.Tests run them with the test fonts): they hold shaping results
    for fixed strings (kerning, a ligature, byte offsets, the missing
    characters, a right-to-left line) computed with those fonts.
