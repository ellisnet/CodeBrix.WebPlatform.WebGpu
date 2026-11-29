//! Host tests of the text facility with real fonts: reading a font and its refusals, the metrics,
//! the character map and the missing characters, shaping (kerning on and off, a ligature as one
//! cluster, UTF-8 byte offsets, letter spacing, a right-to-left line, the `.notdef` glyph and its
//! advance), measuring several lines, outlines, rasterising a real glyph, and laying text out
//! through the atlas (whole-pixel quads, the glyphs kept per size and subpixel step, a missing
//! character drawn as `.notdef` when it has ink and reported either way, the lines' baselines).
//! Shaping values are those of the same fonts (Roboto's are the ones the Animation crate's text
//! tests hold too).
//!
//! THE FONTS ARE NOT IN THIS CRATE (OFL fonts are allowed in tests and samples only, never in a
//! package or a crate): they are the test project's, tests/CodeBrix.WebPlatform.WebGpu.Tests/Fonts/
//! (Roboto-Regular.ttf and Open Sans, each family with its OFL.txt, from the owner's
//! CodeBrix.Platform.Fonts.* repositories). The folder is given by the environment variable
//! CODEBRIX_WEBGPU_TEST_FONTS (the .NET test that runs these tests sets it); without it the tests
//! look for that folder from this crate's place in the repository, and a test that finds no font
//! says so and passes without checking.

use std::path::PathBuf;

use crate::text::{glyph_outline, measure_text, rasterize_glyph, shape_text, Font, GlyphAtlas, GlyphAtlasOptions, MissingCharacter, OutlineCommand, ShapingOptions};

fn font(folder: &str, file: &str) -> Option<Font> {
    let root = match std::env::var("CODEBRIX_WEBGPU_TEST_FONTS") {
        Ok(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../tests/CodeBrix.WebPlatform.WebGpu.Tests/Fonts"),
    };
    let path = root.join(folder).join(file);
    match std::fs::read(&path) {
        Ok(bytes) => Some(Font::from_bytes(bytes).unwrap()),
        Err(_) if std::env::var("CODEBRIX_WEBGPU_TEST_FONTS").is_ok() => panic!("CODEBRIX_WEBGPU_TEST_FONTS is set, but {} cannot be read", path.display()),
        Err(_) => {
            eprintln!("SKIPPED: no test font at {} (set CODEBRIX_WEBGPU_TEST_FONTS)", path.display());
            None
        }
    }
}

fn roboto() -> Option<Font> {
    font("Roboto", "Roboto-Regular.ttf")
}

fn open_sans() -> Option<Font> {
    font("OpenSans", "OpenSans-Regular.ttf")
}

fn plain() -> ShapingOptions {
    ShapingOptions::default()
}

#[test]
fn bytes_that_are_not_a_font_are_refused_with_what_to_pass() {
    //Act
    let empty = Font::from_bytes(Vec::new()).unwrap_err();
    let junk = Font::from_bytes(b"not a font at all".to_vec()).unwrap_err();
    //Assert
    assert!(empty.contains("it is empty") && empty.contains("TrueType or OpenType"), "{empty}");
    assert!(junk.contains("could not be read as a font"), "{junk}");
}

#[test]
fn a_font_has_its_family_name_metrics_and_an_identity_its_clones_share() {
    let Some(roboto) = roboto() else { return };
    //Act
    let metrics = roboto.metrics(2048.0);
    let clone = roboto.clone();
    //Assert
    assert_eq!(roboto.family_name(), "Roboto");
    assert_eq!(roboto.units_per_em(), 2048.0);
    assert!(roboto.glyph_count() > 1000, "{}", roboto.glyph_count());
    assert_eq!(clone, roboto);
    assert_eq!(clone.id(), roboto.id());
    assert_ne!(Font::from_bytes(font_bytes_of(&roboto)).unwrap(), roboto, "a font read again is another font");
    // Roboto's hhea line: ascender 1900, descender -500, no gap; cap height 1456, x height 1082.
    assert_eq!((metrics.ascent, metrics.descent, metrics.line_gap, metrics.line_height), (1900.0, 500.0, 0.0, 2400.0));
    assert_eq!((metrics.cap_height, metrics.x_height), (1456.0, 1082.0));
    let small = roboto.metrics(20.48);
    assert!((small.ascent - 19.0).abs() < 1e-4 && (small.line_height - 24.0).abs() < 1e-4, "{small:?}");
    assert_eq!(roboto.metrics(-1.0).line_height, 0.0);
}

fn font_bytes_of(_font: &Font) -> Vec<u8> {
    let root = match std::env::var("CODEBRIX_WEBGPU_TEST_FONTS") {
        Ok(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../tests/CodeBrix.WebPlatform.WebGpu.Tests/Fonts"),
    };
    std::fs::read(root.join("Roboto").join("Roboto-Regular.ttf")).unwrap()
}

#[test]
fn the_character_map_tells_which_characters_the_font_lacks_without_shaping() {
    let Some(roboto) = roboto() else { return };
    //Assert
    assert!(roboto.has_char('A') && roboto.glyph_for_char('A').is_some());
    assert_eq!(roboto.glyph_for_char('日'), None);
    assert_eq!(roboto.missing_characters("A日B שלום"), vec![
        MissingCharacter { text_index: 1, character: '日' },
        MissingCharacter { text_index: 6, character: 'ש' },
        MissingCharacter { text_index: 8, character: 'ל' },
        MissingCharacter { text_index: 10, character: 'ו' },
        MissingCharacter { text_index: 12, character: 'ם' },
    ]);
    assert!(roboto.missing_characters("Hello, world\n").is_empty(), "a line break is not missing");
    assert!(roboto.missing_characters("of\u{200C}fice").is_empty(), "a zero-width non-joiner is invisible, never missing");
}

#[test]
fn kerning_is_applied_and_can_be_switched_off() {
    let Some(roboto) = roboto() else { return };
    // At 2048 pixels one pixel is one font unit: "AV" is kerned to 2553 (plain advances 1320 +
    // 1320); "HH" has no kerning pair (2922 both ways).
    let no_kerning = ShapingOptions { kerning: false, ..plain() };
    assert_eq!(shape_text(&roboto, "AV", 2048.0, &plain()).width, 2553.0);
    assert_eq!(shape_text(&roboto, "AV", 2048.0, &no_kerning).width, 2640.0);
    assert_eq!(shape_text(&roboto, "HH", 2048.0, &plain()).width, 2922.0);
    assert_eq!(shape_text(&roboto, "HH", 2048.0, &no_kerning).width, 2922.0);
    // Scaled: the same at a twentieth of the size.
    assert!((shape_text(&roboto, "AV", 102.4, &plain()).width - 127.65).abs() < 1e-3);
}

#[test]
fn a_ligature_is_one_cluster_and_offsets_are_utf8_bytes() {
    let Some(roboto) = roboto() else { return };
    //Act: Roboto's "ffi" ligature - "office" is o, ffi, c, e
    let office = shape_text(&roboto, "office", 20.0, &plain());
    let accented = shape_text(&roboto, "éa", 20.0, &plain());
    //Assert
    assert_eq!(office.glyphs.iter().map(|g| g.text_index).collect::<Vec<_>>(), vec![0, 1, 4, 5]);
    assert_eq!(accented.glyphs.last().unwrap().text_index, 2, "\"é\" is two bytes");
    assert!(office.missing.is_empty() && !office.right_to_left);
    let sum: f32 = office.glyphs.iter().map(|g| g.advance).sum();
    assert!((sum - office.width).abs() < 1e-4);
    for pair in office.glyphs.windows(2) {
        assert!((pair[0].x + pair[0].advance - pair[1].x).abs() < 1e-4, "each glyph starts where the last ended");
    }
}

#[test]
fn letter_spacing_goes_after_every_cluster() {
    let Some(roboto) = roboto() else { return };
    //Act
    let tight = shape_text(&roboto, "office", 20.0, &plain());
    let wide = shape_text(&roboto, "office", 20.0, &ShapingOptions { letter_spacing: 2.0, ..plain() });
    //Assert: four clusters, four times the spacing
    assert!((wide.width - tight.width - 8.0).abs() < 1e-4, "{} -> {}", tight.width, wide.width);
    assert!((wide.glyphs[1].x - tight.glyphs[1].x - 2.0).abs() < 1e-4);
}

#[test]
fn a_missing_character_becomes_notdef_with_a_sensible_advance_and_is_reported() {
    let (Some(roboto), Some(open)) = (roboto(), open_sans()) else { return };
    //Act: "日" is in neither font; Roboto's .notdef is a box with an advance of 908 units
    let shaped = shape_text(&roboto, "A日B", 2048.0, &plain());
    let open_shaped = shape_text(&open, "A日B", 100.0, &plain());
    //Assert
    assert_eq!(shaped.missing, vec![MissingCharacter { text_index: 1, character: '日' }]);
    assert_eq!(shaped.glyphs.len(), 3);
    assert!(shaped.glyphs[1].is_missing && shaped.glyphs[1].glyph_id == 0);
    assert!(!shaped.glyphs[0].is_missing && !shaped.glyphs[2].is_missing);
    assert_eq!(shaped.glyphs[1].advance, 908.0);
    assert!(open_shaped.glyphs[1].advance > 10.0, "never a zero advance");
    assert!(glyph_outline(&roboto, 0).bounds.is_some(), "Roboto's .notdef has ink (a box)");
    assert!(glyph_outline(&open, 0).bounds.is_none(), "Open Sans's .notdef has none");
}

#[test]
fn a_right_to_left_line_is_shaped_right_to_left_in_drawing_order() {
    let Some(roboto) = roboto() else { return };
    //Act: Roboto has no Hebrew; the line is still shaped right to left (and reported missing)
    let shaped = shape_text(&roboto, "שלום", 20.0, &plain());
    //Assert
    assert!(shaped.right_to_left);
    assert_eq!(shaped.missing.len(), 4);
    assert_eq!(shaped.glyphs[0].text_index, 6, "drawing order is visual: the last character comes first");
    assert!(!shape_text(&roboto, "abc", 20.0, &plain()).right_to_left);
}

#[test]
fn nothing_is_shaped_for_empty_text_or_a_size_that_cannot_be_drawn() {
    let Some(roboto) = roboto() else { return };
    assert!(shape_text(&roboto, "", 20.0, &plain()).glyphs.is_empty());
    for size in [0.0, -2.0, f32::NAN] {
        let shaped = shape_text(&roboto, "abc", size, &plain());
        assert!(shaped.glyphs.is_empty() && shaped.width == 0.0 && shaped.size == 0.0, "{size}");
    }
}

#[test]
fn measuring_gives_each_lines_width_and_the_vertical_metrics() {
    let Some(roboto) = roboto() else { return };
    //Act
    let one = measure_text(&roboto, "AV", 2048.0, &plain());
    let two = measure_text(&roboto, "AV\r\nHH", 2048.0, &plain());
    let empty = measure_text(&roboto, "", 2048.0, &plain());
    //Assert
    assert_eq!((one.width, one.line_count, one.height), (2553.0, 1, 2400.0));
    assert_eq!(two.line_widths, vec![2553.0, 2922.0], "a \\r before the line break is dropped");
    assert_eq!((two.width, two.line_count), (2922.0, 2));
    assert_eq!(two.height, 1900.0 + 500.0 + 2400.0);
    assert_eq!((two.ascent, two.descent, two.line_gap, two.line_height), (1900.0, 500.0, 0.0, 2400.0));
    assert_eq!((empty.width, empty.line_count, empty.height), (0.0, 1, 2400.0));
}

#[test]
fn outlines_are_font_units_with_y_up() {
    let Some(roboto) = roboto() else { return };
    //Act
    let o = glyph_outline(&roboto, roboto.glyph_for_char('O').unwrap());
    let space = glyph_outline(&roboto, roboto.glyph_for_char(' ').unwrap());
    let beyond = glyph_outline(&roboto, roboto.glyph_count() + 10);
    //Assert
    assert_eq!(o.commands.iter().filter(|c| matches!(c, OutlineCommand::MoveTo { .. })).count(), 2, "an O has an outer and an inner contour");
    let b = o.bounds.unwrap();
    assert!(b.min_y < 0.0 && b.min_y > -50.0 && b.max_y > 1400.0 && b.max_y < 1520.0, "{b:?}: from just below the baseline to about the cap height");
    assert!(space.commands.is_empty() && space.bounds.is_none());
    assert!(beyond.commands.is_empty());
}

#[test]
fn a_real_glyph_is_rasterised_above_the_baseline_with_full_coverage_inside() {
    let Some(roboto) = roboto() else { return };
    //Act: "I" at 64 pixels: a bar about 6 pixels wide and 45.5 pixels tall (the cap height)
    let i = rasterize_glyph(&roboto, roboto.glyph_for_char('I').unwrap(), 64.0, 0.0);
    //Assert
    assert!(i.top <= -46 && i.top >= -48, "{i:?}");
    assert!(i.top + i.height as i32 >= 1 && i.top + i.height as i32 <= 2, "{i:?}: down to the baseline and the one-pixel margin");
    assert!(i.width >= 8 && i.width <= 14, "{i:?}");
    let middle_row = (i.height / 2) as usize * i.width as usize;
    let row = &i.coverage[middle_row..middle_row + i.width as usize];
    assert_eq!(row[0], 0, "the margin");
    assert_eq!(row[row.len() - 1], 0, "the margin");
    assert_eq!(row.iter().filter(|c| **c == 255).count(), 5, "{row:?}: five full columns, the edges partly covered");
    assert!(row.iter().filter(|c| **c > 0 && **c < 255).count() == 2, "{row:?}");
    assert!(rasterize_glyph(&roboto, roboto.glyph_for_char(' ').unwrap(), 64.0, 0.0).is_empty());
}

#[test]
fn laying_out_puts_quads_on_whole_pixels_and_keeps_each_glyph_once_per_size() {
    let Some(roboto) = roboto() else { return };
    //Arrange
    let mut atlas = GlyphAtlas::new(GlyphAtlasOptions::default());
    atlas.take_dirty();
    //Act
    let first = atlas.layout_text(&roboto, "Hello, world", 24.0, &plain()).unwrap();
    let glyphs = atlas.glyph_count();
    let dirty = atlas.take_dirty();
    let revision = atlas.revision();
    let again = atlas.layout_text(&roboto, "Hello, world", 24.0, &plain()).unwrap();
    let after_again = atlas.revision();
    let larger = atlas.layout_text(&roboto, "Hello", 48.0, &plain()).unwrap();
    //Assert
    assert_eq!(first.quads.len(), 11, "every glyph with ink: the space has none");
    assert_eq!(glyphs, 9, "H e l o , w r d and the space, each once");
    assert!(dirty.is_some());
    assert_eq!(again, first, "the same text at the same size gives the same quads");
    assert_eq!(after_again, revision, "the second layout added nothing");
    assert_eq!(atlas.glyph_count(), glyphs + 4, "the larger size added its own H e l o");
    for q in &first.quads {
        assert_eq!((q.x.fract(), q.y.fract()), (0.0, 0.0), "{q:?}");
        assert_eq!((q.width, q.height), (q.source.width as f32, q.source.height as f32));
        assert!(q.y < 0.0, "ink above the baseline: {q:?}");
        assert_eq!(q.line, 0);
    }
    let width = shape_text(&roboto, "Hello, world", 24.0, &plain()).width;
    assert_eq!(first.metrics.width, width);
    assert_eq!(first.lines.len(), 1);
    assert_eq!((first.lines[0].first_quad, first.lines[0].quad_count, first.lines[0].text_end), (0, 11, 12));
    let (left, top, right, bottom) = first.ink_bounds().unwrap();
    assert!(left <= 2.0 && right >= width - 2.0 && top < -15.0 && bottom > 0.0, "{:?}", first.ink_bounds());
    assert!(larger.quads[0].height > first.quads[0].height * 1.8);
}

#[test]
fn subpixel_steps_rasterise_a_glyph_once_per_step() {
    let Some(roboto) = roboto() else { return };
    //Arrange
    let mut whole = GlyphAtlas::new(GlyphAtlasOptions::default());
    let mut quarter = GlyphAtlas::new(GlyphAtlasOptions { subpixel_positions: 4, ..GlyphAtlasOptions::default() });
    let text = "llllllllll";
    //Act
    whole.layout_text(&roboto, text, 13.0, &plain()).unwrap();
    let quads = quarter.layout_text(&roboto, text, 13.0, &plain()).unwrap();
    //Assert
    assert_eq!(whole.glyph_count(), 1);
    assert!(quarter.glyph_count() > 1 && quarter.glyph_count() <= 4, "{}", quarter.glyph_count());
    assert!(quads.quads.iter().all(|q| q.x.fract() == 0.0));
}

#[test]
fn a_missing_character_is_drawn_as_notdef_when_it_has_ink_and_reported_either_way() {
    let (Some(roboto), Some(open)) = (roboto(), open_sans()) else { return };
    //Arrange
    let mut atlas = GlyphAtlas::new(GlyphAtlasOptions::default());
    //Act
    let r = atlas.layout_text(&roboto, "A日B", 32.0, &plain()).unwrap();
    let o = atlas.layout_text(&open, "A日B", 32.0, &plain()).unwrap();
    //Assert
    assert_eq!(r.quads.len(), 3);
    assert!(r.quads[1].is_missing && r.quads[1].glyph_id == 0, "Roboto's box");
    assert_eq!(o.quads.len(), 2, "Open Sans's .notdef has no ink: nothing to draw");
    for laid in [&r, &o] {
        assert_eq!(laid.missing, vec![MissingCharacter { text_index: 1, character: '日' }]);
        assert!(laid.has_missing_characters());
    }
}

#[test]
fn lines_break_at_line_feeds_with_baselines_on_whole_pixels() {
    let Some(roboto) = roboto() else { return };
    //Arrange
    let mut atlas = GlyphAtlas::new(GlyphAtlasOptions::default());
    //Act: line height at 25 pixels is 2400 * 25 / 2048 = 29.297
    let laid = atlas.layout_text(&roboto, "Top\n\nBottom 日", 25.0, &plain()).unwrap();
    //Assert
    assert_eq!(laid.lines.len(), 3);
    assert_eq!(laid.lines.iter().map(|l| l.baseline).collect::<Vec<_>>(), vec![0.0, 29.0, 59.0]);
    assert_eq!(laid.lines[1].quad_count, 0, "an empty line");
    assert_eq!((laid.lines[2].text_start, laid.lines[2].text_end), (5, 15));
    assert_eq!(laid.metrics.line_count, 3);
    assert!(laid.quads.iter().filter(|q| q.line == 2).all(|q| q.y > 29.0 && q.y < 59.0 && q.y + q.height >= 59.0), "the third line's ink sits on its own baseline");
    assert_eq!(laid.missing, vec![MissingCharacter { text_index: 12, character: '日' }], "offsets into the whole text");
    let third = &laid.lines[2];
    assert!(laid.quads[third.first_quad..third.first_quad + third.quad_count].iter().all(|q| q.line == 2 && q.text_index >= 5));
}

#[test]
fn a_size_that_cannot_be_drawn_is_refused_by_the_atlas() {
    let Some(roboto) = roboto() else { return };
    let mut atlas = GlyphAtlas::new(GlyphAtlasOptions::default());
    let error = atlas.layout_text(&roboto, "A", 0.0, &plain()).unwrap_err();
    assert!(error.to_string().contains("above 0"), "{error}");
    assert!(atlas.glyph(&roboto, 1, f32::NAN).is_err());
}
