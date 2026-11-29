//! Host tests of the paragraph layout with the real test fonts (see tests.rs for where they come
//! from): wrap points, a word longer than the box, the spaces at a break, `\n`, each alignment's
//! offsets, the break-anywhere option, the line and height limits and what they cut, shrink to
//! fit, an empty text, a width of zero or NaN, a right-to-left line, missing characters, and that
//! the outline positions and the atlas quads describe the same layout. Expected widths are taken
//! from `shape_text` of the same font, so the tests hold the layout to the font's real shaping.

use std::path::PathBuf;

use crate::text::{fit_paragraph, layout_paragraph, shape_text, Font, GlyphAtlas, GlyphAtlasOptions, LineEnd, Paragraph, ParagraphOptions, ShapingOptions, TextAlign};

fn roboto() -> Option<Font> {
    let root = match std::env::var("CODEBRIX_WEBGPU_TEST_FONTS") {
        Ok(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../tests/CodeBrix.WebPlatform.WebGpu.Tests/Fonts"),
    };
    let path = root.join("Roboto").join("Roboto-Regular.ttf");
    match std::fs::read(&path) {
        Ok(bytes) => Some(Font::from_bytes(bytes).unwrap()),
        Err(_) if std::env::var("CODEBRIX_WEBGPU_TEST_FONTS").is_ok() => panic!("CODEBRIX_WEBGPU_TEST_FONTS is set, but {} cannot be read", path.display()),
        Err(_) => {
            eprintln!("SKIPPED: no test font at {} (set CODEBRIX_WEBGPU_TEST_FONTS)", path.display());
            None
        }
    }
}

fn width_of(font: &Font, text: &str, size: f32) -> f32 {
    shape_text(font, text, size, &ShapingOptions::default()).width
}

fn in_box(width: f32) -> ParagraphOptions {
    ParagraphOptions { width, ..ParagraphOptions::default() }
}

fn line_texts<'a>(paragraph: &Paragraph, text: &'a str) -> Vec<&'a str> {
    paragraph.lines.iter().map(|l| &text[l.text_start..l.text_end]).collect()
}

const FOX: &str = "the quick brown fox jumps over the lazy dog";

#[test]
fn a_paragraph_wraps_after_spaces_at_the_last_word_that_fits() {
    let Some(font) = roboto() else { return };
    //Arrange: room for "the quick brown" and a little, not for "the quick brown fox"
    let width = width_of(&font, "the quick brown", 20.0) + 3.0;
    assert!(width_of(&font, "the quick brown fox", 20.0) > width);
    //Act
    let paragraph = layout_paragraph(&font, FOX, 20.0, &in_box(width));
    //Assert
    let lines = line_texts(&paragraph, FOX);
    assert_eq!(lines[0], "the quick brown");
    assert_eq!(lines.join(" "), FOX, "every word is laid out once, in order");
    assert!(paragraph.lines.iter().all(|l| l.width <= width), "{:?}", paragraph.lines);
    assert!(paragraph.lines[..paragraph.lines.len() - 1].iter().all(|l| l.end == LineEnd::Wrapped));
    assert_eq!(paragraph.lines.last().unwrap().end, LineEnd::TextEnd);
    assert_eq!(paragraph.lines[0].width, width_of(&font, "the quick brown", 20.0), "the width is the line's own shaping");
    assert!(paragraph.fits() && !paragraph.truncated && paragraph.text_end == FOX.len());
    for (index, line) in paragraph.lines.iter().enumerate() {
        assert_eq!(line.baseline, index as f32 * paragraph.line_height);
        assert!(paragraph.line_glyphs(index).iter().all(|g| g.line == index && g.text_index >= line.text_start && g.text_index < line.text_end));
    }
}

#[test]
fn a_word_wider_than_the_box_is_broken_inside_itself_as_a_last_resort() {
    let Some(font) = roboto() else { return };
    //Arrange
    let text = "a Supercalifragilistic word";
    let width = width_of(&font, "Supercal", 20.0) + 0.5;
    //Act
    let paragraph = layout_paragraph(&font, text, 20.0, &in_box(width));
    //Assert
    let lines = line_texts(&paragraph, text);
    assert_eq!(lines[0], "a", "the long word goes to a line of its own first");
    assert_eq!(lines[1], "Supercal");
    assert_eq!(paragraph.lines[1].end, LineEnd::WordBroken);
    let rebuilt: String = paragraph.lines.iter().map(|l| &text[l.text_start..l.next_start]).collect();
    assert_eq!(rebuilt, text, "the lines and the spaces between them are the whole text");
    assert!(lines[1..].concat().starts_with("Supercalifragilistic"), "{lines:?}");
    assert!(paragraph.lines.iter().all(|l| l.width <= width + 1.0e-3));
    assert!(!paragraph.fits(), "a broken word is not a fit");
}

#[test]
fn spaces_at_a_break_count_neither_towards_the_width_nor_the_next_line() {
    let Some(font) = roboto() else { return };
    //Arrange: "aaa" fits, "aaa    a" does not
    let text = "aaa    aaa";
    let width = width_of(&font, "aaa", 20.0) + 1.0;
    //Act
    let paragraph = layout_paragraph(&font, text, 20.0, &in_box(width));
    let unwrapped = layout_paragraph(&font, "abc   ", 20.0, &ParagraphOptions::default());
    //Assert
    assert_eq!(line_texts(&paragraph, text), vec!["aaa", "aaa"]);
    assert_eq!(paragraph.lines[0].width, width_of(&font, "aaa", 20.0));
    assert_eq!((paragraph.lines[0].text_end, paragraph.lines[0].next_start, paragraph.lines[1].text_start), (3, 7, 7));
    assert_eq!(unwrapped.lines[0].width, width_of(&font, "abc", 20.0), "spaces at a line's end never count");
}

#[test]
fn a_line_break_in_the_text_still_breaks_and_crlf_is_one_break() {
    let Some(font) = roboto() else { return };
    //Arrange
    let text = "one\r\ntwo\n\nthree";
    //Act
    let paragraph = layout_paragraph(&font, text, 20.0, &in_box(1000.0));
    //Assert
    assert_eq!(line_texts(&paragraph, text), vec!["one", "two", "", "three"]);
    let ends: Vec<LineEnd> = paragraph.lines.iter().map(|l| l.end).collect();
    assert_eq!(ends, vec![LineEnd::LineBreak, LineEnd::LineBreak, LineEnd::LineBreak, LineEnd::TextEnd]);
    assert_eq!(paragraph.lines[0].next_start, 5);
    assert_eq!(paragraph.height, paragraph.ascent + paragraph.descent + 3.0 * paragraph.line_height);
}

#[test]
fn each_alignment_moves_each_line_by_the_space_left_over_or_half_of_it() {
    let Some(font) = roboto() else { return };
    //Arrange
    let text = "abc\nlonger line";
    let options = |align| ParagraphOptions { width: 300.0, align, ..ParagraphOptions::default() };
    //Act
    let left = layout_paragraph(&font, text, 20.0, &options(TextAlign::Left));
    let right = layout_paragraph(&font, text, 20.0, &options(TextAlign::Right));
    let center = layout_paragraph(&font, text, 20.0, &options(TextAlign::Center));
    //Assert
    for index in 0..2 {
        let width = left.lines[index].width;
        assert_eq!(left.lines[index].x, 0.0);
        assert_eq!(right.lines[index].x, 300.0 - width);
        assert_eq!(center.lines[index].x, (300.0 - width) / 2.0);
        for ((l, r), c) in left.line_glyphs(index).iter().zip(right.line_glyphs(index)).zip(center.line_glyphs(index)) {
            assert_eq!(r.x - l.x, right.lines[index].x);
            assert_eq!(c.x - l.x, center.lines[index].x);
        }
    }
    assert_eq!(TextAlign::default(), TextAlign::Left);
}

#[test]
fn without_a_width_lines_are_aligned_within_the_widest() {
    let Some(font) = roboto() else { return };
    //Act
    let paragraph = layout_paragraph(&font, "a\nwide line", 20.0, &ParagraphOptions { align: TextAlign::Right, ..ParagraphOptions::default() });
    //Assert
    assert_eq!(paragraph.box_width, f32::INFINITY);
    assert_eq!(paragraph.lines[0].x, paragraph.content_width - paragraph.lines[0].width);
    assert_eq!(paragraph.lines[1].x, 0.0);
}

#[test]
fn break_anywhere_breaks_between_any_two_characters_without_counting_as_a_broken_word() {
    let Some(font) = roboto() else { return };
    //Arrange
    let text = "abcdefghij";
    let width = width_of(&font, "abcde", 20.0) + 0.5;
    //Act
    let anywhere = layout_paragraph(&font, text, 20.0, &ParagraphOptions { width, break_anywhere: true, ..ParagraphOptions::default() });
    //Assert
    assert_eq!(line_texts(&anywhere, text).concat(), text);
    assert!(line_texts(&anywhere, text)[0].starts_with("abcde"));
    assert!(anywhere.lines[..anywhere.lines.len() - 1].iter().all(|l| l.end == LineEnd::Wrapped));
    assert!(anywhere.fits());
}

#[test]
fn a_line_limit_or_a_height_limit_cuts_the_rest_and_says_where() {
    let Some(font) = roboto() else { return };
    //Arrange
    let width = width_of(&font, "the quick brown", 20.0) + 3.0;
    let metrics = font.metrics(20.0);
    //Act
    let two = layout_paragraph(&font, FOX, 20.0, &ParagraphOptions { width, max_lines: Some(2), ..ParagraphOptions::default() });
    let by_height = layout_paragraph(&font, FOX, 20.0, &ParagraphOptions { width, max_height: Some(metrics.ascent + metrics.descent + metrics.line_height + 0.5), ..ParagraphOptions::default() });
    let none = layout_paragraph(&font, FOX, 20.0, &ParagraphOptions { width, max_height: Some(metrics.ascent), ..ParagraphOptions::default() });
    let all = layout_paragraph(&font, FOX, 20.0, &ParagraphOptions { width, max_lines: Some(99), ..ParagraphOptions::default() });
    //Assert
    assert_eq!(two.lines.len(), 2);
    assert!(two.truncated && !two.fits());
    assert_eq!(two.text_end, two.lines[1].text_end);
    assert_eq!(by_height.lines, two.lines);
    assert!(by_height.truncated && by_height.height <= metrics.ascent + metrics.descent + metrics.line_height + 0.5);
    assert!(none.lines.is_empty() && none.truncated && none.height == 0.0 && none.text_end == 0);
    assert!(!all.truncated && all.text_end == FOX.len());
}

#[test]
fn shrink_to_fit_finds_the_largest_size_that_fits_between_the_bounds() {
    let Some(font) = roboto() else { return };
    //Arrange
    let options = ParagraphOptions { width: 200.0, max_lines: Some(2), ..ParagraphOptions::default() };
    //Act
    let fit = fit_paragraph(&font, FOX, 4.0, 80.0, &options);
    let larger = layout_paragraph(&font, FOX, fit.size + 1.0 / 64.0, &options);
    let roomy = fit_paragraph(&font, "hi", 4.0, 30.0, &options);
    let hopeless = fit_paragraph(&font, FOX, 40.0, 80.0, &options);
    //Assert
    assert!(fit.fits && fit.paragraph.fits() && fit.size > 4.0 && fit.size < 80.0);
    assert_eq!(fit.size * 64.0, (fit.size * 64.0).round(), "a multiple of 1/64 pixel");
    assert!(!larger.fits(), "1/64 pixel more does not fit");
    assert_eq!(fit.paragraph, layout_paragraph(&font, FOX, fit.size, &options));
    assert!(roomy.fits && roomy.size == 30.0, "the maximum when it fits");
    assert!(!hopeless.fits && hopeless.size == 40.0 && hopeless.paragraph.truncated, "the minimum, marked, when nothing fits");
}

#[test]
fn an_empty_text_is_one_empty_line_and_a_bad_size_is_an_empty_paragraph() {
    let Some(font) = roboto() else { return };
    //Act
    let empty = layout_paragraph(&font, "", 20.0, &in_box(100.0));
    let limited = layout_paragraph(&font, "", 20.0, &ParagraphOptions { max_lines: Some(0), ..ParagraphOptions::default() });
    let bad = layout_paragraph(&font, "text", f32::NAN, &in_box(100.0));
    //Assert
    assert_eq!(empty.lines.len(), 1);
    assert!(empty.glyphs.is_empty() && empty.lines[0].width == 0.0 && empty.fits());
    assert_eq!(empty.height, empty.ascent + empty.descent);
    assert!(limited.lines.is_empty() && !limited.truncated, "nothing was cut from an empty text");
    assert!(bad.lines.is_empty() && bad.size == 0.0);
}

#[test]
fn a_width_of_zero_or_nan_puts_one_cluster_on_each_line() {
    let Some(font) = roboto() else { return };
    //Act
    let zero = layout_paragraph(&font, "ab cd", 20.0, &in_box(0.0));
    let nan = layout_paragraph(&font, "ab cd", 20.0, &in_box(f32::NAN));
    //Assert
    assert_eq!(line_texts(&zero, "ab cd"), vec!["a", "b", "c", "d"]);
    assert_eq!(zero.lines, nan.lines);
    assert_eq!(zero.box_width, 0.0);
    assert!(!zero.fits());
}

#[test]
fn a_right_to_left_line_keeps_its_direction_and_missing_characters_are_reported() {
    let Some(font) = roboto() else { return };
    //Arrange: Roboto has no Hebrew and no CJK
    let text = "ab \u{05E9}\u{05DC}\u{05D5}\u{05DD}\n\u{4E00}x";
    //Act
    let paragraph = layout_paragraph(&font, text, 20.0, &in_box(1000.0));
    let hebrew = layout_paragraph(&font, "\u{05E9}\u{05DC}\u{05D5}\u{05DD}", 20.0, &in_box(1000.0));
    //Assert
    assert!(hebrew.lines[0].right_to_left);
    assert!(!paragraph.lines[0].right_to_left, "a line's direction is its first strong character's; no reordering");
    assert!(paragraph.has_missing_characters());
    let cjk = paragraph.missing.iter().find(|m| m.character == '\u{4E00}').unwrap();
    assert_eq!(cjk.text_index, text.find('\u{4E00}').unwrap());
    assert!(paragraph.glyphs.iter().any(|g| g.is_missing && g.glyph_id == 0));
}

#[test]
fn the_outline_positions_and_the_atlas_quads_describe_the_same_layout() {
    let Some(font) = roboto() else { return };
    //Arrange
    let options = ParagraphOptions { width: 180.0, align: TextAlign::Center, ..ParagraphOptions::default() };
    let paragraph = layout_paragraph(&font, FOX, 18.0, &options);
    let mut atlas = GlyphAtlas::new(GlyphAtlasOptions::default());
    //Act
    let quads = atlas.paragraph_quads(&font, &paragraph).unwrap();
    //Assert: every glyph with ink has its quad, in order, on the same line, at the snapped place
    let inked: Vec<_> = paragraph.glyphs.iter().filter(|g| !atlas.glyph(&font, g.glyph_id, paragraph.size).unwrap().rect.is_empty()).collect();
    assert_eq!(quads.quads.len(), inked.len());
    for (quad, glyph) in quads.quads.iter().zip(inked) {
        let placed = atlas.glyph(&font, glyph.glyph_id, paragraph.size).unwrap();
        let line = &paragraph.lines[glyph.line];
        assert_eq!((quad.glyph_id, quad.text_index, quad.line), (glyph.glyph_id, glyph.text_index, glyph.line));
        assert_eq!(quad.x - placed.left as f32, glyph.x.round());
        assert_eq!(quad.y - placed.top as f32, line.baseline.round() + (glyph.y - line.baseline).round());
        assert!((quad.x - placed.left as f32 - glyph.x).abs() <= 0.5);
    }
    assert_eq!(quads.lines.len(), paragraph.lines.len());
    for (text_line, line) in quads.lines.iter().zip(&paragraph.lines) {
        assert_eq!((text_line.text_start, text_line.text_end, text_line.width), (line.text_start, line.text_end, line.width));
    }
    assert_eq!(quads.metrics.line_count, paragraph.lines.len());
}
