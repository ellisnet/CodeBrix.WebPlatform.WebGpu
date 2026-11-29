================================================================================
UPGRADE NOTES: ab_glyph_rasterizer (glyph coverage in the WebGpu package's
crate set)
================================================================================

Read the generic procedure, UPGRADING A VENDORED LIBRARY in the
MAINTAINER-README.txt at the repository root, and the wgpu notes beside this
folder (../wgpu/UPGRADE-README.txt: how the crate set's lock is resolved
against its masters), first. This file holds what is particular to
ab_glyph_rasterizer.

WHERE IT COMES FROM
-------------------
The `ab_glyph_rasterizer` crate (https://crates.io/crates/ab_glyph_rasterizer,
of the ab-glyph project: exact area coverage of lines, quadratic and cubic
Bezier curves into a buffer of floats, one a pixel). Declared licence
"Apache-2.0"; its LICENSE file is the Apache License 2.0 text alone (no
copyright line in it). Its src/raster.rs says it is "Forked/repurposed from
`font-rs` code" (https://github.com/raphlinus/font-rs, "Copyright 2015 Google
Inc.", Apache-2.0, with "Modifications copyright (C) 2020 Alex Butler") and that
its cubic Bezier drawing is "adapted from stb_truetype" (nothings/stb, public
domain or MIT at the user's choice); the notices header lists both as credits.
It was approved by the owner BY NAME AT 0.1.10 (the glyph rasteriser of the
text facility; zeno was the alternative and was not taken). A newer version
is a new approval. It is in ../../vendor exactly as crates.io published it,
never patched.

WHAT IS PINNED
--------------
../../webgpu-crates/Cargo.toml names `ab_glyph_rasterizer = "=0.1.10"` with
its default features (`std`). Its one optional dependency, `libm` (the float
functions for a build without std), stays OFF: a browser frontend has std, so
the crate uses std's float functions, and the lock names no dependency of it
(libm, which the set carries for other crates, is not used by it). The crate
needs no other crate. The first-party crate codebrix-webgpu names the same
version exactly.

HOW THE CRATE USES IT
---------------------
codebrix-webgpu's src/text/raster.rs (rasterize_outline): a glyph outline in
font units is scaled to the size, flipped to y down, moved onto a bitmap with
one empty pixel round the ink, and drawn with Rasterizer::draw_line,
draw_quad and draw_cubic (contours closed by a line back to their start);
for_each_pixel's accumulated coverage, made absolute and capped at 1 (the
non-zero rule fonts need where contours overlap), becomes one byte a pixel.
Only Rasterizer and point are used.

THINGS TO WATCH
---------------
  - THE CRATE'S OWN TESTS (tests/issues.rs) are part of the crate as
    published; never run from the vendored copy.
  - THE COVERAGE CONTRACT. The crate's host tests (src/text/tests_atlas.rs:
    a square, a hole, overlapping contours, an open contour, a half-pixel
    offset; src/text/tests.rs: a real glyph) pin what the rasteriser gives. A
    new version that changes coverage at an edge shows there first; run them
    (WebGpu.Tests) after an upgrade, and the GraphicsDemo "text" scene in a
    browser.
  - libm. If a later version makes `libm` a required dependency, or a build
    asks for it, stop and ask the owner before adding it.
