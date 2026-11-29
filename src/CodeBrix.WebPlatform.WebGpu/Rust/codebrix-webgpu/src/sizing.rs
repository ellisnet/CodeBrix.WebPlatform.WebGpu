//! The size of a canvas's surface: the canvas's displayed size in CSS pixels times the browser's
//! device pixel ratio, within the device's largest texture - made smaller by ONE factor on both
//! sides when it is larger, so that the surface keeps the canvas's aspect.

/// The device pixel ratio to use: the browser's, or 1 when it gives none (or nonsense).
pub(crate) fn pixel_ratio(reported: Option<f64>) -> f64 {
    reported.filter(|r| r.is_finite() && *r > 0.0).unwrap_or(1.0)
}

/// A canvas's surface: its size in surface pixels and the factor it was made smaller by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SurfaceSize {
    /// The surface's width in pixels.
    pub(crate) width: u32,
    /// The surface's height in pixels.
    pub(crate) height: u32,
    /// Surface pixels per device pixel: 1, or below 1 when the displayed size times the pixel
    /// ratio is larger than the device's largest texture (the same factor on both sides).
    pub(crate) scale: f64,
}

/// The surface for a canvas displayed at `css_width` x `css_height` CSS pixels: each side the CSS
/// size times `pixel_ratio`, rounded, at least 1. When the longer side would be larger than
/// `limit` (the device's `max_texture_dimension_2d`) BOTH sides are multiplied by the one factor
/// that brings the longer side to the limit, so the surface keeps the canvas's aspect (the browser
/// stretches the surface over the canvas). None while the canvas is not laid out (no size).
pub(crate) fn surface_size(css_width: i32, css_height: i32, pixel_ratio: f64, limit: u32) -> Option<SurfaceSize> {
    if css_width <= 0 || css_height <= 0 {
        return None;
    }
    let limit = limit.max(1);
    let (width, height) = (f64::from(css_width) * pixel_ratio, f64::from(css_height) * pixel_ratio);
    let longer = width.max(height);
    let scale = if longer > f64::from(limit) { f64::from(limit) / longer } else { 1.0 };
    let side = |device: f64| ((device * scale).round() as u32).clamp(1, limit);
    Some(SurfaceSize { width: side(width), height: side(height), scale })
}

#[cfg(test)]
mod tests {
    use super::{pixel_ratio, surface_size, SurfaceSize};

    fn sides(css_width: i32, css_height: i32, ratio: f64, limit: u32) -> Option<(u32, u32)> {
        surface_size(css_width, css_height, ratio, limit).map(|s| (s.width, s.height))
    }

    #[test]
    fn the_surface_is_the_displayed_size_times_the_ratio() {
        assert_eq!(surface_size(388, 218, 2.0, 8192), Some(SurfaceSize { width: 776, height: 436, scale: 1.0 }));
        assert_eq!(sides(976, 549, 1.0, 8192), Some((976, 549)));
        assert_eq!(sides(100, 50, 1.25, 8192), Some((125, 63)));
    }

    #[test]
    fn a_canvas_without_a_size_has_no_surface() {
        assert_eq!(surface_size(0, 100, 1.0, 8192), None);
        assert_eq!(surface_size(100, -1, 1.0, 8192), None);
    }

    #[test]
    fn the_surface_stays_within_the_device_limit_and_keeps_the_aspect() {
        //Arrange: 5000 x 3000 CSS pixels at ratio 2 would be 10000 x 6000
        //Act
        let cut = surface_size(5000, 3000, 2.0, 8192).unwrap();
        //Assert: both sides by the one factor 8192 / 10000
        assert_eq!((cut.width, cut.height), (8192, 4915));
        assert!((cut.scale - 0.8192).abs() < 1e-12);
        let aspect = f64::from(cut.width) / f64::from(cut.height);
        assert!((aspect - 5000.0 / 3000.0).abs() < 1e-3, "the aspect is kept: {aspect}");
        assert_eq!(sides(1, 1, 0.1, 8192), Some((1, 1)));
    }

    #[test]
    fn a_tall_canvas_is_cut_by_its_height() {
        //Arrange + Act: 2880 x 5120 CSS pixels at ratio 2 (a 5K screen turned upright)
        let cut = surface_size(2880, 5120, 2.0, 8192).unwrap();
        //Assert
        assert_eq!((cut.width, cut.height), (4608, 8192));
        assert!((cut.scale - 0.8).abs() < 1e-12);
    }

    #[test]
    fn a_surface_exactly_at_the_limit_is_not_cut() {
        assert_eq!(surface_size(4096, 2304, 2.0, 8192), Some(SurfaceSize { width: 8192, height: 4608, scale: 1.0 }));
    }

    #[test]
    fn a_missing_or_nonsense_ratio_is_one() {
        assert_eq!(pixel_ratio(None), 1.0);
        assert_eq!(pixel_ratio(Some(0.0)), 1.0);
        assert_eq!(pixel_ratio(Some(f64::NAN)), 1.0);
        assert_eq!(pixel_ratio(Some(1.5)), 1.5);
    }
}
