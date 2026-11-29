//! [`TextBackdrop`]: what lies under a renderer's drawing where its own drawing is transparent -
//! the background coverage text corrects its edges for when nothing of the drawing is under it
//! ([`CoverageBackground::Auto`](crate::text::CoverageBackground::Auto)). Not in C#.

use crate::color::Color;

/// What lies under a renderer's drawing where the drawing itself leaves its target transparent
/// (Not in C#). It decides coverage text's edges where nothing drawn in the layer is under the
/// text ([`CoverageBackground::Auto`](crate::text::CoverageBackground::Auto)); nothing else uses
/// it.
///
/// AN [`AnimationLayer`](crate::rendering::AnimationLayer) works it out from its canvas each
/// frame (unless set with [`AnimationLayerControl::set_text_backdrop`](crate::rendering::AnimationLayerControl::set_text_backdrop)):
/// on a TRANSPARENT canvas whose host clears to transparent (the default), [`Page`](TextBackdrop::Page);
/// on an OPAQUE canvas - or a transparent one cleared to an opaque colour - [`Color`](TextBackdrop::Color)
/// of the host's clear colour; otherwise [`Unknown`](TextBackdrop::Unknown). A picture target's
/// layer and an [`OffscreenRenderer`](crate::rendering::OffscreenRenderer) take
/// [`Unknown`](TextBackdrop::Unknown) unless told ([`OffscreenRenderer::set_text_backdrop`](crate::rendering::OffscreenRenderer::set_text_backdrop)).
/// Lower canvas layers are not seen: where a lower layer draws under the text, tell the layer
/// (its colour) or pass a [`CoverageBackground`](crate::text::CoverageBackground) with the text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextBackdrop {
    /// The PAGE, through a transparent canvas. The canvas host writes the layers' pixels onto the
    /// page in sRGB-ENCODED values and the browser composites them over the page in encoded
    /// values, as it composites its own text: coverage text there needs no correction and is
    /// exact over any page colour.
    Page,
    /// An opaque colour the drawing is composited over in LINEAR light: an opaque canvas's clear
    /// colour, a lower layer of one colour, the colour an application cleared its texture to.
    Color(Color),
    /// Not known (the default of an offscreen renderer and a picture target's layer): coverage
    /// text takes the background its colour implies (white for dark text, black for light text).
    #[default]
    Unknown,
}

impl TextBackdrop {
    /// What lies under a renderer's drawing on this canvas frame, as an
    /// [`AnimationLayer`](crate::rendering::AnimationLayer) works it out: the page through a
    /// transparent canvas cleared to transparent, the host's clear colour on an opaque canvas (or
    /// a transparent one cleared to an opaque colour), else not known. For an
    /// [`OffscreenRenderer`](crate::rendering::OffscreenRenderer) drawing into a canvas frame's
    /// texture: `renderer.set_text_backdrop(TextBackdrop::of_canvas_frame(&frame))` each frame.
    pub fn of_canvas_frame(frame: &codebrix_webgpu::CanvasFrame<'_>) -> TextBackdrop {
        let c = frame.clear_color;
        TextBackdrop::of_canvas(frame.target.alpha_mode == codebrix_webgpu::wgpu::CompositeAlphaMode::PreMultiplied, [c.r, c.g, c.b, c.a])
    }

    /// What lies under a canvas layer: from the canvas's alpha mode and the host's clear colour
    /// (linear, premultiplied).
    pub(crate) fn of_canvas(transparent: bool, clear: [f64; 4]) -> TextBackdrop {
        let a = clear[3];
        if transparent && a <= 0.0 {
            return TextBackdrop::Page;
        }
        if a >= 1.0 || !transparent {
            let enc = |c: f64| {
                let c = if a > 0.0 { (c / a).clamp(0.0, 1.0) } else { 0.0 };
                let v = if c <= 0.0031308 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 };
                (v * 255.0).round() as u8
            };
            return TextBackdrop::Color(Color::from_rgb(enc(clear[0]), enc(clear[1]), enc(clear[2])));
        }
        TextBackdrop::Unknown
    }
}
