//! Text (not in C#: the desktop libraries draw text through their own font stacks): fonts from
//! BYTES, shaping, glyph outlines, coverage rasterising, a glyph atlas and measuring - the shared
//! text facility of the CodeBrix.WebPlatform.WebGpu crates, as [`decode_png`](crate::decode_png)
//! and [`decode_jpeg`](crate::decode_jpeg) are their shared image decoders.
//!
//! FONTS FROM BYTES ONLY. A [`Font`] is made from the bytes of a TrueType or OpenType file that
//! the application hands over (fetched from its backend with a generated `_bytes` call, or packed
//! into the frontend with `include_bytes!`). There is no path, no system font and NO FALLBACK
//! FONT: a character the font lacks is drawn as the font's own `.notdef` glyph (glyph 0) and is
//! REPORTED ([`MissingCharacter`]), never looked up in another font.
//!
//! SEPARATE FUNCTIONS, so that an application carries only what it calls (unused code is dropped
//! when the application is built):
//! - [`Font::from_bytes`], [`Font::metrics`], [`Font::glyph_for_char`],
//!   [`Font::missing_characters`] - reading the font file (no shaping, no rasterising);
//! - [`shape_text`] - one line shaped through harfrust (kerning, ligatures, contextual forms,
//!   marks) into positioned glyphs ([`ShapedText`]); the shaping tables come with it;
//! - [`measure_text`] - the width of every line and the vertical metrics ([`TextMetrics`]);
//! - [`glyph_outline`] - a glyph's outline in font units ([`GlyphOutline`]);
//! - [`rasterize_glyph`] / [`rasterize_outline`] - an outline turned into coverage, one byte a
//!   pixel ([`GlyphBitmap`]), by ab_glyph_rasterizer;
//! - [`GlyphAtlas`] - an incremental glyph atlas with a pixel buffer the CALLER uploads, and
//!   [`GlyphAtlas::layout_text`], the call a renderer that draws text as textured quads makes:
//!   "this string at this size" becomes a list of [`GlyphQuad`]s (an atlas rectangle and where to
//!   put it) and the metrics ([`TextQuads`]);
//! - [`layout_paragraph`] - a PARAGRAPH: the text wrapped within a width (at spaces, measured
//!   with the font's real shaping; `\n` still breaks; a word wider than the box broken inside
//!   itself as a last resort; optionally between any two characters), each line aligned
//!   ([`TextAlign`]), an optional limit of lines or height with what was cut ([`Paragraph`]:
//!   every glyph with its glyph id and EXACT pen position, for drawing outlines);
//!   [`fit_paragraph`] - the largest size at which a whole text fits a box; and
//!   [`GlyphAtlas::paragraph_quads`] - the same paragraph as atlas quads ([`TextQuads`]);
//! - [`GlyphAtlas::create_texture`] and [`GlyphAtlas::upload_to`] - optional helpers that make a
//!   `wgpu` texture of the atlas and write the changed part into it.
//!
//! Nothing here needs a GPU except the two upload helpers, so the whole facility is tested on the
//! host. Nothing here draws: colour, alpha, rotation and scale are the caller's (a sprite batch
//! drawing the quads with a tint, for example), and so is alignment, except in a paragraph.
//!
//! UNITS. Sizes are the em size in PIXELS (the pixels the caller draws in: CSS pixels times the
//! device pixel ratio for crisp text on a canvas). Positions are pixels, x to the right and y DOWN,
//! from the text's ORIGIN: the start of the first line's pen, ON ITS BASELINE. Outlines are in the
//! font's own units, y UP, as the font stores them.
//!
//! THE SUBPIXEL POLICY. [`GlyphAtlas::layout_text`] puts every glyph's bitmap on WHOLE pixels of
//! the text's own grid: each line's baseline is rounded to a whole pixel, and each glyph's pen
//! position is rounded to a whole pixel (the default, [`GlyphAtlasOptions::subpixel_positions`]
//! 1) or to the nearest of 2, 3 or 4 horizontal steps, each step rasterised as a glyph of its own
//! (sharper spacing in small text, more atlas entries). Vertical positions are never subpixel.
//! So text is crisp when its origin lands on a whole pixel and it is drawn at the size it was laid
//! out at, unscaled and unrotated; a scaled or rotated quad is filtered by the sampler (lay out at
//! the size you draw at, and use linear filtering for turned text).
//!
//! THE SIZE KEY. The atlas keeps each glyph once per (font, glyph, size, subpixel step); sizes are
//! taken to the nearest 1/64 pixel. Each new size adds a full set of glyphs: draw text that grows
//! or shrinks over time at one size and scale its quads, rather than laying it out at every size.
//!
//! WHAT IS NOT HERE: hyphenation and justified text (a paragraph wraps at spaces or, if asked,
//! between characters, and aligns left, right or centred; [`GlyphAtlas::layout_text`] and
//! [`measure_text`] break only at `\n`), the Unicode bidirectional algorithm (a line is shaped as
//! one run in the direction of its first strong character; MIXED DIRECTIONS ON ONE LINE ARE NOT
//! REORDERED, in a paragraph too), vertical text, hinting (outlines are
//! unhinted), colour and bitmap glyphs (emoji draw as their outline glyph, if any), font
//! variations (the default instance of a variable font is used).

mod atlas;
mod atlas_upload;
mod font;
mod layout;
mod measure;
mod outline;
mod packer;
mod paragraph;
mod raster;
mod shaping;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_atlas;
#[cfg(test)]
mod tests_paragraph;

pub use atlas::{AtlasError, AtlasGlyph, AtlasPixelFormat, AtlasRect, GlyphAtlas, GlyphAtlasOptions};
pub use font::{Font, FontMetrics, MissingCharacter};
pub use layout::{GlyphQuad, TextLine, TextQuads};
pub use measure::{measure_text, TextMetrics};
pub use outline::{glyph_outline, GlyphOutline, OutlineBounds, OutlineCommand};
pub use paragraph::{fit_paragraph, layout_paragraph, LineEnd, Paragraph, ParagraphFit, ParagraphGlyph, ParagraphLine, ParagraphOptions, TextAlign};
pub use raster::{rasterize_glyph, rasterize_outline, GlyphBitmap, MAX_RASTER_SIZE};
pub use shaping::{shape_text, ShapedGlyph, ShapedText, ShapingOptions};
