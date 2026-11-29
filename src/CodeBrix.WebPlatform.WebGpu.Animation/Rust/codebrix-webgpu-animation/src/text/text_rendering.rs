//! [`TextRendering`]: how text is drawn - as filled glyph OUTLINES (the default) or as COVERAGE
//! TEXT (glyphs rasterised once into an alpha atlas and drawn as tinted masks on whole device
//! pixels) - and [`CoverageBackground`], the colour coverage text corrects its edges for. Not in
//! C#.

use crate::color::Color;

/// The largest em size, in DEVICE pixels, that coverage text is drawn at: a text whose glyphs
/// would be larger is drawn as outlines instead (at such sizes the outline renderer's edges are
/// as good, and the atlas keeps its memory for small text). Not in C#.
pub const COVERAGE_TEXT_MAX_SIZE: f32 = 64.0;

/// The horizontal subpixel steps of coverage text: a glyph's pen is placed at the nearest quarter
/// of a device pixel along the line (each step rasterised as an atlas entry of its own), its
/// baseline on a whole device pixel. Not in C#.
pub const COVERAGE_SUBPIXEL_STEPS: u32 = 4;

/// How text is drawn (Not in C#). Every text API of the crate takes it - the text shapes'
/// options ([`TextShapeOptions::rendering`](crate::shapes::TextShapeOptions::rendering)), the
/// text block ([`TextBlockShape::set_text_rendering`](crate::shapes::TextBlockShape::set_text_rendering)),
/// a session render's override ([`SessionRenderOptions::text_rendering`](crate::SessionRenderOptions::text_rendering))
/// and the low-level door ([`VectorScene::draw_text_layout`](crate::rendering::VectorScene::draw_text_layout)).
///
/// OUTLINES (the default) fill each glyph's outline in the vector renderer (4x multisampling:
/// five levels of edge coverage, positions exactly as laid out) - right for large, turned,
/// skewed, scaled-over-time and gradient-filled text, and what every application that does not
/// ask for coverage text gets, unchanged.
///
/// COVERAGE draws each glyph as a mask from a glyph atlas: the glyph rasterised once by
/// `codebrix_webgpu::text::rasterize_outline` (exact area coverage, 256 levels) at its size in
/// DEVICE pixels, the baseline on a whole device pixel and the pen at the nearest quarter of a
/// device pixel ([`COVERAGE_SUBPIXEL_STEPS`]), the mask drawn texel for texel (no filtering, no
/// blur) in the text's colour, its edges made so that they have the weight of text a browser
/// draws (its sRGB-value blend) over what is under them ([`CoverageBackground`]). It is for upright text that
/// does not change size from frame to frame, at small and medium sizes. It FALLS BACK TO
/// OUTLINES by itself - nothing breaks - for a text whose transform is not a uniform scale with a
/// quarter turn (0, 90, 180 or 270 degrees) and a move, a glyph whose em size in device pixels
/// is above [`COVERAGE_TEXT_MAX_SIZE`], a gradient or picture fill, a session paint look (line or
/// flat drawing) and text inside a mask (a destination-in / -out group). The device pixel ratio
/// enters when the scene is DRAWN (the transform's scale at that moment), so a scene recorded for
/// one ratio and drawn at another is rasterised at the new size, never scaled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextRendering {
    /// Filled glyph outlines (the default).
    #[default]
    Outlines,
    /// Coverage text, its edges made for the given background.
    Coverage(CoverageBackground),
}

impl TextRendering {
    /// Coverage text with the automatic background ([`CoverageBackground::Auto`]).
    pub const COVERAGE: TextRendering = TextRendering::Coverage(CoverageBackground::Auto);

    /// True for coverage text.
    pub fn is_coverage(&self) -> bool {
        matches!(self, TextRendering::Coverage(_))
    }
}

/// What coverage text's partly covered pixels are made for (Not in C#).
///
/// WHY: a browser blends text in sRGB-ENCODED values. Where a pixel of the drawing is blended over
/// what lies under it in LINEAR light - inside the renderer's own targets (over something the
/// layer drew), over an opaque canvas's clear colour or a lower canvas layer, in an application's
/// texture - plain coverage makes thin dark text on a light background lighter. Coverage text
/// then works out, per pixel, the colour a browser's blend gives over a background colour `B` and
/// writes the alpha and colour that give EXACTLY that colour (to 8-bit rounding, in every
/// channel) when blended over `B` in linear light; over another background it is an
/// approximation tuned for `B`. Where a pixel reaches the PAGE through a transparent canvas, the
/// canvas host writes it in sRGB-encoded values and the browser composites it over the page as it
/// composites its own text: there PLAIN coverage is already exact, over any page colour, and a
/// correction would make the text too heavy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CoverageBackground {
    /// The default, and right without any setting in each of these cases: (a) over the topmost
    /// opaque, solid-colour, axis-aligned RECTANGLE drawn earlier in the layer that holds the whole
    /// text and that nothing drawn after it covers there (a plot's, legend's or tooltip's
    /// background, a bar under a label; looked for in the text's own group first, then below it),
    /// corrected for that rectangle; (b) otherwise - nothing drawn in the layer under the text, or
    /// more than one thing - by the renderer's [`TextBackdrop`](crate::rendering::TextBackdrop):
    /// over the PAGE through a transparent canvas plain (exact over any page), over an opaque
    /// canvas corrected for its clear colour, and, where the backdrop is not known (an offscreen
    /// renderer not told, a picture target's layer), as [`FromTint`](CoverageBackground::FromTint).
    #[default]
    Auto,
    /// Corrected for the background the text's colour implies, composited in linear light: white
    /// for dark text (an sRGB-encoded luminance of one half or less), black for light text. Right
    /// over a white (black) area of the layer, an opaque canvas or a texture of that colour; NOT
    /// over the page through a transparent canvas (too heavy there).
    FromTint,
    /// Corrected for this colour (its alpha is ignored: taken as opaque), composited in linear
    /// light. Right when that colour is under the text IN the layer or under the layer on an
    /// opaque canvas, a lower canvas layer, or an application's texture cleared to it; NOT for the
    /// page behind a transparent canvas - there use `Auto` or [`Page`](CoverageBackground::Page).
    Color(Color),
    /// Plain coverage, no correction: right where the text lies over the PAGE through a
    /// transparent canvas (the page's own sRGB-value compositing makes it exact over any page
    /// colour); elsewhere it has the weight of linear blending (as outlines have).
    Page,
}
