//! [`Font`]: one font file read from its bytes (never from a path, never a system font), its
//! vertical metrics at a size ([`FontMetrics`]), its character map and the characters it lacks
//! ([`MissingCharacter`]). Reading a font needs no shaping and no rasteriser.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

use harfrust::font::name::NameId;
use harfrust::{Direction, Feature, GlyphId, Script, ShapePlan, Tag};

thread_local! {
    static NEXT_FONT_ID: Cell<u64> = const { Cell::new(1) };
}

/// One font, read from the bytes of a TrueType or OpenType file (or one face of a collection).
/// A cheap SHARED HANDLE: a clone is the same font (the same [`id`](Font::id), the same bytes,
/// the same caches), so hand clones to everything that draws with it.
///
/// There is no system font and no fallback font: text in a font is drawn with that font's glyphs
/// alone, and a character it lacks becomes its `.notdef` glyph (glyph 0), reported as a
/// [`MissingCharacter`].
#[derive(Clone)]
pub struct Font {
    inner: Rc<FontInner>,
}

struct FontInner {
    id: u64,
    font: harfrust::Font,
    family_name: String,
    units_per_em: f32,
    ascent: f32,
    descent: f32,
    line_gap: f32,
    cap_height: f32,
    x_height: f32,
    plans: RefCell<HashMap<(bool, u32, bool), Rc<ShapePlan>>>,
}

/// The vertical metrics of a font at one size, in PIXELS, every value positive or zero: the
/// ascent above the baseline, the descent below it, the font's extra gap between lines, and the
/// distance from one baseline to the next (`ascent + descent + line_gap`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FontMetrics {
    /// The em size the metrics are for, in pixels.
    pub size: f32,
    /// How far the font's line reaches above the baseline.
    pub ascent: f32,
    /// How far the font's line reaches below the baseline (a positive number).
    pub descent: f32,
    /// The font's extra space between the bottom of one line and the top of the next.
    pub line_gap: f32,
    /// The distance from one baseline to the next: `ascent + descent + line_gap`.
    pub line_height: f32,
    /// The height of a capital letter above the baseline (the font's value; 0.7 em when the font
    /// gives none).
    pub cap_height: f32,
    /// The height of a lowercase x above the baseline (the font's value; half an em when the font
    /// gives none).
    pub x_height: f32,
}

/// A character of a text that the font's character map does not hold: its UTF-8 BYTE offset in
/// the text and the character. Default-ignorable characters (format characters, variation
/// selectors and the like) are never reported: shaping makes them invisible either way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MissingCharacter {
    /// The character's UTF-8 byte offset in the text.
    pub text_index: usize,
    /// The character.
    pub character: char,
}

impl fmt::Debug for Font {
    /// The font's number and family name (not its bytes).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Font").field("id", &self.inner.id).field("family_name", &self.inner.family_name).field("units_per_em", &self.inner.units_per_em).finish_non_exhaustive()
    }
}

impl PartialEq for Font {
    /// Two handles are equal when they are the same font (clones of one [`Font::from_bytes`]).
    fn eq(&self, other: &Font) -> bool {
        self.inner.id == other.inner.id
    }
}

impl Eq for Font {}

impl Font {
    /// Reads a font from the bytes of a TrueType (.ttf) or OpenType (.otf) file - for a font
    /// collection (.ttc), its first face. The bytes are kept by the font. A variable font is used
    /// at its default instance.
    ///
    /// Err, with a message that says what to pass instead: empty bytes, bytes that are not a font
    /// file, a font with no glyphs.
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Font, String> {
        Font::from_collection(bytes, 0)
    }

    /// Reads face `index` (0 = the first) of a font collection, or face 0 of a single font file.
    /// The same rules and messages as [`Font::from_bytes`]; a face the file does not hold is
    /// refused.
    pub fn from_collection(bytes: Vec<u8>, index: u32) -> Result<Font, String> {
        if bytes.is_empty() {
            return Err("The data could not be read as a font: it is empty. Pass the bytes of a TrueType or OpenType font file.".to_string());
        }
        let Some(font) = harfrust::Font::new(bytes, index) else {
            return Err(if index == 0 {
                "The data could not be read as a font: pass the bytes of a TrueType or OpenType font file, as it was stored.".to_string()
            } else {
                format!("The data could not be read as face {index} of a font: pass the bytes of a TrueType or OpenType font file, and the number of a face the collection holds (0 for the first).")
            });
        };
        if font.num_glyphs() == 0 {
            return Err("The data could not be read as a font: it holds no glyphs. Pass the bytes of a TrueType or OpenType font file.".to_string());
        }
        let metrics = font.metrics();
        let units_per_em = f32::from(metrics.units_per_em.max(1));
        // The line: the typographic metrics when the font asks for them, else hhea's, else the
        // typographic ones, else the Windows ones, else 0.8 / 0.2 em.
        let line = match (metrics.use_typo_metrics, metrics.typo_line, metrics.hhea_line) {
            (true, Some(typo), _) => Some((typo.ascender.to_f32(), typo.descender.to_f32(), typo.line_gap.to_f32())),
            (_, _, Some(hhea)) if hhea.ascender.to_f32() > 0.0 || hhea.descender.to_f32() < 0.0 => Some((hhea.ascender.to_f32(), hhea.descender.to_f32(), hhea.line_gap.to_f32())),
            (_, Some(typo), _) => Some((typo.ascender.to_f32(), typo.descender.to_f32(), typo.line_gap.to_f32())),
            _ => metrics.win_line.map(|win| (win.ascender.to_f32(), win.descender.to_f32(), 0.0)),
        };
        let (ascent, descent, line_gap) = match line {
            Some((a, d, g)) if a > 0.0 || d < 0.0 => (a.max(0.0), (-d).max(0.0), g.max(0.0)),
            _ => (units_per_em * 0.8, units_per_em * 0.2, 0.0),
        };
        let cap_height = metrics.cap_height.map(|c| c.to_f32()).filter(|c| *c > 0.0).unwrap_or(units_per_em * 0.7);
        let x_height = metrics.x_height.map(|x| x.to_f32()).filter(|x| *x > 0.0).unwrap_or(units_per_em * 0.5);
        let family_name = font
            .names()
            .get(NameId::FAMILY_NAME)
            .and_then(|n| n.english_or_first())
            .map(|l| l.name().chars().collect::<String>())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Unnamed font".to_string());
        let id = NEXT_FONT_ID.with(|n| {
            let id = n.get();
            n.set(id + 1);
            id
        });
        Ok(Font { inner: Rc::new(FontInner { id, font, family_name, units_per_em, ascent, descent, line_gap, cap_height, x_height, plans: RefCell::new(HashMap::new()) }) })
    }

    /// A number no other font of this program has (clones share it): the key a glyph atlas keeps
    /// the font's glyphs under.
    pub fn id(&self) -> u64 {
        self.inner.id
    }

    /// The family name from the font's name table ("Roboto"), or "Unnamed font".
    pub fn family_name(&self) -> &str {
        &self.inner.family_name
    }

    /// The font's design units per em (the unit of [`glyph_outline`](crate::text::glyph_outline)).
    pub fn units_per_em(&self) -> f32 {
        self.inner.units_per_em
    }

    /// How many glyphs the font holds (glyph ids run from 0, the `.notdef` glyph, to one less).
    pub fn glyph_count(&self) -> u32 {
        self.inner.font.num_glyphs()
    }

    /// The vertical metrics at an em size in pixels ([`FontMetrics`]; a size that is not a
    /// positive number gives zeros).
    pub fn metrics(&self, size: f32) -> FontMetrics {
        let size = if size.is_finite() && size > 0.0 { size } else { 0.0 };
        let scale = size / self.inner.units_per_em;
        let (ascent, descent, line_gap) = (self.inner.ascent * scale, self.inner.descent * scale, self.inner.line_gap * scale);
        FontMetrics { size, ascent, descent, line_gap, line_height: ascent + descent + line_gap, cap_height: self.inner.cap_height * scale, x_height: self.inner.x_height * scale }
    }

    /// The glyph the font's character map gives a character (None: the font lacks it; shaping
    /// then uses glyph 0, `.notdef`).
    pub fn glyph_for_char(&self, character: char) -> Option<u32> {
        self.inner.font.charmap().map_unicode(character).map(|g| g.to_u32()).filter(|g| *g != 0)
    }

    /// True when the font's character map holds the character.
    pub fn has_char(&self, character: char) -> bool {
        self.glyph_for_char(character).is_some()
    }

    /// The characters of `text` the font lacks, in text order, without shaping it (line breaks
    /// and other control characters are not reported, nor are default-ignorable ones) - to check
    /// a string before showing it.
    pub fn missing_characters(&self, text: &str) -> Vec<MissingCharacter> {
        text.char_indices().filter(|(_, c)| !c.is_control() && !is_default_ignorable(*c) && !self.has_char(*c)).map(|(text_index, character)| MissingCharacter { text_index, character }).collect()
    }

    /// A glyph's own advance width at an em size, in pixels (without shaping: no kerning).
    pub fn glyph_advance(&self, glyph_id: u32, size: f32) -> f32 {
        self.advance_units(glyph_id) * size / self.inner.units_per_em
    }

    /// The font read from the bytes (harfrust's re-export of read-fonts' model).
    pub(crate) fn face(&self) -> &harfrust::Font {
        &self.inner.font
    }

    /// A glyph's advance in font units.
    pub(crate) fn advance_units(&self, glyph_id: u32) -> f32 {
        self.inner.font.glyph_metrics().h_advance(GlyphId::new(glyph_id))
    }

    /// The advance a missing character takes, font units: the `.notdef` glyph's own when it is
    /// above 0, else the space's, else half an em.
    pub(crate) fn missing_advance_units(&self) -> f32 {
        let notdef = self.advance_units(0);
        if notdef > 0.0 {
            return notdef;
        }
        if let Some(space) = self.glyph_for_char(' ') {
            let a = self.advance_units(space);
            if a > 0.0 {
                return a;
            }
        }
        self.inner.units_per_em * 0.5
    }

    /// The shape plan for a direction, a script and the kerning switch, made once and kept (a
    /// plan is costly to make and is the same for every text of that kind).
    pub(crate) fn plan(&self, direction: Direction, script: Option<Script>, kerning: bool) -> Rc<ShapePlan> {
        let key = (direction == Direction::RightToLeft, script.map(|s| u32::from_be_bytes(s.tag().to_be_bytes())).unwrap_or(0), kerning);
        if let Some(found) = self.inner.plans.borrow().get(&key) {
            return found.clone();
        }
        let features: Vec<Feature> = if kerning { Vec::new() } else { vec![Feature::new(Tag::new(b"kern"), 0, ..)] };
        let plan = Rc::new(ShapePlan::new(&self.inner.font, direction, script, None, &features));
        self.inner.plans.borrow_mut().insert(key, plan.clone());
        plan
    }
}

/// Unicode's default-ignorable code points (format characters, variation selectors and the
/// like): never reported as missing.
pub(crate) fn is_default_ignorable(c: char) -> bool {
    matches!(c as u32,
        0x00AD | 0x034F | 0x061C | 0x115F..=0x1160 | 0x17B4..=0x17B5 | 0x180B..=0x180F
        | 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x206F | 0x3164 | 0xFE00..=0xFE0F
        | 0xFEFF | 0xFFA0 | 0xFFF0..=0xFFF8 | 0x1BCA0..=0x1BCA3 | 0x1D173..=0x1D17A
        | 0xE0000..=0xE0FFF)
}
