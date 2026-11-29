//! The "Text" scene: text from codebrix-webgpu's text facility (fonts from the backend's bytes,
//! shaped, rasterised into a glyph atlas and laid out into quads) drawn through the graphics
//! crate's SpriteBatch by the text layer (text_layer.rs), at several sizes, with its own clock, and
//! read-outs of the atlas (its size as it grows, the glyphs it holds, the texture made again and the
//! regions uploaded) and of the characters each font reported missing. It is the scene for judging
//! by eye how the facility's text looks; nothing here compares pixels.

use codebrix_webgpu::text::{Font, MissingCharacter};
use codebrix_webgpu::{wgpu, CanvasClock, CanvasLayers, GpuContext, RendererHandle, WebGpuCanvas};
use codebrix_webgpu_graphics::GraphicsContext;
use dioxus::prelude::*;

use crate::generated::api::fonts;
use crate::page_cache;
use crate::text_layer::{TextFonts, TextRenderer, TextView, LADDER_SIZES};

/// Fetches the scene's two fonts from the backend (kept by the page cache) and reads them.
async fn load_fonts() -> Result<TextFonts, String> {
    let mut read = Vec::new();
    for (file, family) in [("roboto-regular.ttf", "Roboto"), ("opensans-regular.ttf", "Open Sans")] {
        let bytes = page_cache::bytes(&format!("font:{file}"), async move { fonts::font_file_bytes(file).await.map_err(|e| e.message().to_string()) })
            .await
            .map_err(|e| format!("The font {family} ({file}) could not be read from the backend: {e}"))?;
        read.push(Font::from_bytes(bytes.as_ref().clone()).map_err(|e| format!("The font {family} ({file}): {e}"))?);
    }
    let open_sans = read.pop().ok_or("no font")?;
    let roboto = read.pop().ok_or("no font")?;
    Ok(TextFonts { roboto, open_sans })
}

/// The characters a font reported missing, for the read-out.
fn missing_text(missing: &[MissingCharacter]) -> String {
    if missing.is_empty() {
        return "none".to_string();
    }
    missing.iter().map(|m| format!("U+{:04X} at byte {}", m.character as u32, m.text_index)).collect::<Vec<_>>().join(", ")
}

/// The scene: the canvas with the text layer, its clock, and the read-outs.
#[component]
pub fn TextScene(context: GpuContext) -> Element {
    let graphics = use_hook(|| GraphicsContext::wrap_gpu_context(&context));
    let mut text_fonts = use_signal(|| None::<TextFonts>);
    let mut load_error = use_signal(|| None::<String>);
    let view = use_signal(TextView::default);
    let errors = use_signal(Vec::<String>::new);
    let mut paused = use_signal(|| false);
    let clock = use_hook(CanvasClock::new);
    let layers = use_hook(|| CanvasLayers::single(RendererHandle::new(TextRenderer::new(graphics.clone(), text_fonts, view, errors))));
    use_hook(move || {
        spawn(async move {
            match load_fonts().await {
                Ok(loaded) => text_fonts.set(Some(loaded)),
                Err(error) => load_error.set(Some(error)),
            }
        });
    });
    let toggle_clock = {
        let clock = clock.clone();
        move |_| paused.set(clock.toggle())
    };
    let button = "rounded-md bg-slate-800 px-3 py-1.5 text-sm text-slate-100 ring-1 ring-white/10 hover:bg-slate-700";
    let shown = view();
    let fonts_state = match (text_fonts.read().as_ref(), load_error()) {
        (_, Some(error)) => error,
        (Some(f), None) => format!("{} and {}, from the backend's bytes", f.roboto.family_name(), f.open_sans.family_name()),
        (None, None) => "loading...".to_string(),
    };
    let sizes = LADDER_SIZES.iter().map(|s| format!("{s}")).collect::<Vec<_>>().join(", ");
    rsx! {
        WebGpuCanvas {
            context: context.clone(),
            layers,
            clock: clock.clone(),
            clear_color: wgpu::Color { r: 0.01, g: 0.012, b: 0.025, a: 1.0 },
            id: "text-canvas",
            label: "Text drawn from a glyph atlas through the graphics library's sprite batch, at several sizes.",
            class: "aspect-video w-full touch-none select-none rounded-lg ring-1 ring-white/10 focus-visible:outline-2 focus-visible:outline-sky-400",
        }
        div { class: "flex flex-wrap gap-3",
            button { id: "text-clock-toggle", class: "{button}", onclick: toggle_clock, if paused() { "Resume the clock" } else { "Pause the clock" } }
        }
        div { class: "grid gap-4 sm:grid-cols-2",
            div { class: "rounded-lg bg-slate-900 p-4 text-sm ring-1 ring-white/10",
                p { class: "text-slate-300", "Fonts: " span { id: "text-fonts", class: "font-mono text-white", "{fonts_state}" } }
                p { class: "text-slate-300",
                    "Atlas: " span { id: "text-atlas-size", class: "font-mono text-white", "{shown.atlas_size.0} x {shown.atlas_size.1}" } " texels, "
                    span { id: "text-glyphs", class: "font-mono text-white", "{shown.glyphs}" } " glyphs (both atlases)"
                }
                p { class: "text-slate-300",
                    "Atlas textures made: " span { id: "text-textures-made", class: "font-mono text-white", "{shown.textures_made}" }
                    "; region uploads: " span { id: "text-region-uploads", class: "font-mono text-white", "{shown.region_uploads}" }
                }
                p { class: "text-slate-300", "Laid out for pixel ratio " span { id: "text-pixel-ratio", class: "font-mono text-white", "{shown.pixel_ratio}" } }
                p { class: "text-slate-300",
                    "Last batch: " span { id: "text-quads", class: "font-mono text-white", "{shown.quads}" } " quads, "
                    span { id: "text-draw-calls", class: "font-mono text-white", "{shown.draw_calls}" } " draw call(s)"
                }
                p { class: "text-slate-300", "Missing in Roboto: " span { id: "text-missing-roboto", class: "font-mono text-white", "{missing_text(&shown.missing_roboto)}" } }
                p { class: "text-slate-300", "Missing in Open Sans: " span { id: "text-missing-open-sans", class: "font-mono text-white", "{missing_text(&shown.missing_open_sans)}" } }
                p { class: "text-slate-300", "Errors: " span { id: "text-error-count", class: "font-mono text-white", "{errors.read().len()}" } }
                for error in errors.read().iter() {
                    p { class: "font-mono text-red-300", "{error}" }
                }
            }
            div { id: "text-legend", class: "rounded-lg bg-slate-900 p-4 text-sm text-slate-300 ring-1 ring-white/10",
                p { class: "font-semibold text-slate-100", "What the canvas shows" }
                ul { class: "mt-2 list-disc space-y-1 pl-5",
                    li { "Left: Roboto at {sizes} CSS pixels, each laid out once at that size in device pixels and drawn 1:1 from the glyph atlas." }
                    li { "Right: kerning on and off, letter spacing, Open Sans, a tinted half-transparent line, a line centred by its measured width, two lines from a line feed, two characters neither font has (Roboto draws its .notdef box, Open Sans draws nothing; both report them), a line drawn at twice its laid-out size, small text at subpixel and at whole-pixel positions, and a line turning with the clock." }
                    li { "Bottom left: one paragraph wrapped in a box three times - aligned left, right and centred - laid out by the text facility's paragraph layout (word wrap measured with the font's own shaping) and drawn from the glyph atlas, each box outlined." }
                    li { "Bottom right: the glyph atlas itself (white glyphs, straight alpha), which starts small and grows as glyphs are added." }
                }
                p { class: "mt-2 text-slate-400", "The text facility shapes, rasterises and packs; where the text goes, its colour, alpha, alignment, rotation and scale are this layer's - the way a game engine draws its text. The read-outs on this page are HTML." }
            }
        }
    }
}
