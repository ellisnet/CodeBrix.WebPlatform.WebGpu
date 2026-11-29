//! [`BlendPreset`], [`DepthPreset`] and [`CullPreset`]: the usual blend, depth and culling
//! settings by name (C#: the enums of the same names and the internal `Presets`).

/// How a colour target blends a fragment with what is already there (C#: `BlendPreset`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BlendPreset {
    /// No blending: the fragment replaces the pixel.
    #[default]
    Opaque,
    /// Straight (non-premultiplied) alpha: `src * a + dst * (1 - a)`.
    AlphaBlend,
    /// Premultiplied alpha: `src + dst * (1 - a)` - what a canvas layer uses (see
    /// `codebrix_webgpu::CanvasTarget`).
    PremultipliedAlpha,
    /// Additive: `src * a + dst` (glows, particles).
    Additive,
    /// Multiply: `src * dst`.
    Multiply,
    /// Additive for a PREMULTIPLIED source (a render target's texels, a premultiplied tint):
    /// `src + dst` (alpha too). [`Additive`](BlendPreset::Additive) multiplies the colour by alpha a second
    /// time, which takes a half-covered texel of a premultiplied picture down to a quarter.
    PremultipliedAdditive,
    /// Multiply for a PREMULTIPLIED source: `src * dst + dst * (1 - a)`. Where the source is
    /// opaque this is [`Multiply`](BlendPreset::Multiply); where it is transparent the pixel below
    /// is left as it is (a plain `Multiply` of a transparent premultiplied texel - all zeros -
    /// would turn it black). The alpha below is kept (a multiply darkens; it does not change what
    /// is covered).
    PremultipliedMultiply,
}

impl BlendPreset {
    /// The `wgpu` blend state (None for `Opaque`).
    pub fn to_wgpu(self) -> Option<wgpu::BlendState> {
        use wgpu::{BlendComponent as C, BlendFactor as F, BlendOperation as O};
        let state = |color: C, alpha: C| Some(wgpu::BlendState { color, alpha });
        match self {
            BlendPreset::Opaque => None,
            BlendPreset::AlphaBlend => state(C { src_factor: F::SrcAlpha, dst_factor: F::OneMinusSrcAlpha, operation: O::Add }, C { src_factor: F::One, dst_factor: F::OneMinusSrcAlpha, operation: O::Add }),
            BlendPreset::PremultipliedAlpha => state(C { src_factor: F::One, dst_factor: F::OneMinusSrcAlpha, operation: O::Add }, C { src_factor: F::One, dst_factor: F::OneMinusSrcAlpha, operation: O::Add }),
            BlendPreset::Additive => state(C { src_factor: F::SrcAlpha, dst_factor: F::One, operation: O::Add }, C { src_factor: F::One, dst_factor: F::One, operation: O::Add }),
            BlendPreset::Multiply => state(C { src_factor: F::Dst, dst_factor: F::Zero, operation: O::Add }, C { src_factor: F::DstAlpha, dst_factor: F::Zero, operation: O::Add }),
            BlendPreset::PremultipliedAdditive => state(C { src_factor: F::One, dst_factor: F::One, operation: O::Add }, C { src_factor: F::One, dst_factor: F::One, operation: O::Add }),
            BlendPreset::PremultipliedMultiply => state(C { src_factor: F::Dst, dst_factor: F::OneMinusSrcAlpha, operation: O::Add }, C { src_factor: F::Zero, dst_factor: F::One, operation: O::Add }),
        }
    }
}

/// How a pipeline tests and writes depth (C#: `DepthPreset`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DepthPreset {
    /// No depth test; the pipeline still declares the pass's depth format (compare Always, no
    /// writes).
    None,
    /// Nearer fragments win (`Less`) and write depth - the usual 3D setting.
    #[default]
    ReadWrite,
    /// Like `ReadWrite` with `LessEqual` (for re-drawing the same geometry).
    ReadWriteLessEqual,
    /// Test against depth (`LessEqual`) without writing (transparent geometry after opaque).
    ReadOnly,
}

impl DepthPreset {
    /// The compare function and whether depth is written.
    pub fn to_wgpu(self) -> (wgpu::CompareFunction, bool) {
        match self {
            DepthPreset::ReadWrite => (wgpu::CompareFunction::Less, true),
            DepthPreset::ReadWriteLessEqual => (wgpu::CompareFunction::LessEqual, true),
            DepthPreset::ReadOnly => (wgpu::CompareFunction::LessEqual, false),
            DepthPreset::None => (wgpu::CompareFunction::Always, false),
        }
    }
}

/// Which triangles a pipeline discards (C#: `CullPreset`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CullPreset {
    /// Draw both faces.
    #[default]
    None,
    /// Discard back faces (counter-clockwise triangles are front faces) - the usual setting for
    /// closed meshes.
    Back,
    /// Discard front faces.
    Front,
}

impl CullPreset {
    /// The `wgpu` cull mode.
    pub fn to_wgpu(self) -> Option<wgpu::Face> {
        match self {
            CullPreset::None => None,
            CullPreset::Back => Some(wgpu::Face::Back),
            CullPreset::Front => Some(wgpu::Face::Front),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{BlendPreset, CullPreset, DepthPreset};

    #[test]
    fn premultiplied_alpha_is_wgpus_premultiplied_blending() {
        assert_eq!(BlendPreset::PremultipliedAlpha.to_wgpu(), Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING));
        assert_eq!(BlendPreset::Opaque.to_wgpu(), None);
    }

    /// The blend equation of a preset on one colour channel and alpha (no GPU): `src` and `dst`
    /// are `[colour, alpha]`.
    fn blended(preset: BlendPreset, src: [f32; 2], dst: [f32; 2]) -> [f32; 2] {
        let factor = |f: wgpu::BlendFactor| match f {
            wgpu::BlendFactor::Zero => [0.0, 0.0],
            wgpu::BlendFactor::One => [1.0, 1.0],
            wgpu::BlendFactor::SrcAlpha => [src[1], src[1]],
            wgpu::BlendFactor::OneMinusSrcAlpha => [1.0 - src[1], 1.0 - src[1]],
            wgpu::BlendFactor::Dst => dst,
            wgpu::BlendFactor::DstAlpha => [dst[1], dst[1]],
            other => panic!("not used by a preset: {other:?}"),
        };
        let state = preset.to_wgpu().expect("a blending preset");
        let c = |b: wgpu::BlendComponent, i: usize| {
            assert_eq!(b.operation, wgpu::BlendOperation::Add);
            src[i] * factor(b.src_factor)[i] + dst[i] * factor(b.dst_factor)[i]
        };
        [c(state.color, 0), c(state.alpha, 1)]
    }

    #[test]
    fn premultiplied_additive_adds_a_premultiplied_texel_once() {
        // A half-covered white texel, premultiplied: (0.5, a 0.5), over 0.2.
        let src = [0.5, 0.5];
        let dst = [0.2, 1.0];
        let once = blended(BlendPreset::PremultipliedAdditive, src, dst);
        assert!((once[0] - 0.7).abs() < 1e-6, "{once:?}");
        let twice = blended(BlendPreset::Additive, src, dst);
        assert!((twice[0] - 0.45).abs() < 1e-6, "the straight preset multiplies by alpha again: {twice:?}");
        // A straight source under Additive is what PremultipliedAdditive gives for its premultiplied form.
        let straight = blended(BlendPreset::Additive, [1.0, 0.5], dst);
        assert!((straight[0] - once[0]).abs() < 1e-6);
    }

    #[test]
    fn premultiplied_multiply_keeps_the_pixel_under_a_transparent_texel() {
        let dst = [0.8, 1.0];
        // Opaque: the same as Multiply.
        let opaque = blended(BlendPreset::PremultipliedMultiply, [0.5, 1.0], dst);
        assert!((opaque[0] - blended(BlendPreset::Multiply, [0.5, 1.0], dst)[0]).abs() < 1e-6 && (opaque[0] - 0.4).abs() < 1e-6, "{opaque:?}");
        // Transparent (premultiplied zeros): the pixel stays; Multiply would make it black.
        let clear = blended(BlendPreset::PremultipliedMultiply, [0.0, 0.0], dst);
        assert!((clear[0] - 0.8).abs() < 1e-6 && (clear[1] - 1.0).abs() < 1e-6, "{clear:?}");
        assert_eq!(blended(BlendPreset::Multiply, [0.0, 0.0], dst)[0], 0.0);
        // Half-covered black: half as bright.
        let half = blended(BlendPreset::PremultipliedMultiply, [0.0, 0.5], dst);
        assert!((half[0] - 0.4).abs() < 1e-6, "{half:?}");
    }

    #[test]
    fn depth_and_cull_presets() {
        assert_eq!(DepthPreset::ReadOnly.to_wgpu(), (wgpu::CompareFunction::LessEqual, false));
        assert_eq!(DepthPreset::None.to_wgpu(), (wgpu::CompareFunction::Always, false));
        assert_eq!(CullPreset::Back.to_wgpu(), Some(wgpu::Face::Back));
    }
}
