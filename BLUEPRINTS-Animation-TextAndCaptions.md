# CodeBrix.WebPlatform.WebGpu Blueprints: Animation: text and captions

These recipes cover text drawn by the Animation crate, which never uses a
system font: single lines aligned, tracked and measured by their advance and
their ink, several weights of one variable font registered as separate
families, kerning switched on and off, paragraphs wrapped and aligned with
guides drawn from the layout's line metrics, text limited to a box with an
ellipsis, and outlined or gradient-filled lettering with clean contours. They
then animate text - typed out a character at a time behind a caret, faded in
word by word, staggered into place by word or by line - and burn timed
captions parsed from an SRT file into the frame, placed inside a safe area.

Reach for this file when a title, a label, a read-out or a caption has to
line up exactly, move with the animation, or fit a box of fixed size. How the
fonts are fetched and registered is in "Register fonts from backend bytes in
one FontRegistry" in BLUEPRINTS-Animation-SessionsLayersAndTime.md.

This file is one of the CodeBrix.WebPlatform.WebGpu blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Align, track and measure a line of text](#align-track-and-measure-a-line-of-text)
- [Show several weights of one variable font](#show-several-weights-of-one-variable-font)
- [Show kerning on and off, and track text without losing kerning](#show-kerning-on-and-off-and-track-text-without-losing-kerning)
- [Lay out a paragraph: wrap, align and draw guides from line metrics](#lay-out-a-paragraph-wrap-align-and-draw-guides-from-line-metrics)
- [Limit text to a box with an ellipsis and vertical centring](#limit-text-to-a-box-with-an-ellipsis-and-vertical-centring)
- [Outline text with clean contours by merging glyph overlaps](#outline-text-with-clean-contours-by-merging-glyph-overlaps)
- [Outline text outside the glyphs, and fill it with a gradient](#outline-text-outside-the-glyphs-and-fill-it-with-a-gradient)
- [Type text out one character at a time with a caret](#type-text-out-one-character-at-a-time-with-a-caret)
- [Fade words in with a soft reveal](#fade-words-in-with-a-soft-reveal)
- [Stagger words or lines into place](#stagger-words-or-lines-into-place)
- [Burn captions from an SRT file into the frame](#burn-captions-from-an-srt-file-into-the-frame)

## Related blueprints

- [BLUEPRINTS-Animation-SessionsLayersAndTime.md](BLUEPRINTS-Animation-SessionsLayersAndTime.md) - the font registry, the shared header and labels, and the tracks the reveals bind to
- [BLUEPRINTS-Animation-FillsPathsAndEffects.md](BLUEPRINTS-Animation-FillsPathsAndEffects.md) - gradient fills, glyph outlines morphed as paths, and stroke outlines
- [BLUEPRINTS-Animation-CamerasMasksAndSafeAreas.md](BLUEPRINTS-Animation-CamerasMasksAndSafeAreas.md) - the safe-area guides the captions are placed against, and text used as a matte
- [BLUEPRINTS-ModelAndAssetDelivery.md](BLUEPRINTS-ModelAndAssetDelivery.md) - how the backend serves the font files and caption text the frontend fetches
- [BLUEPRINTS-Animation-FormationsAndCombinedMotion.md](BLUEPRINTS-Animation-FormationsAndCombinedMotion.md) - text drawn on by its outlines, set along a path or sent as a train of letters
- [BLUEPRINTS-Animation-VectorSceneAndCoverageText.md](BLUEPRINTS-Animation-VectorSceneAndCoverageText.md) - small coverage-text labels, and what text shows for characters a font lacks
- [BLUEPRINTS-DrawingAndShaders.md](BLUEPRINTS-DrawingAndShaders.md) - GPU text through a glyph atlas when the Animation crate is not used
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - subjects no application in this repository shows yet

---

## Lines of text and fonts

### Align, track and measure a line of text

**Also seen in.** every scene's labels through the shared `label` helper (mod.rs)

**When you want this.** Titles, labels and read-outs drawn on the canvas need to
line up: centred on a point, right-aligned to a margin, spaced out for effect, or
laid end to end by their real widths.

**The shape.** `TextShape::new(text, x, y, size, &fonts, TextShapeOptions)` makes
a line anchored ON THE BASELINE at `(x, y)` with `size` as the em size, in
calibrated units. `TextShapeOptions` carries the colour, `align` (left, centre or
right about the anchor) and `tracking` (extra letter spacing in ems). The shape
answers `left()`, `width()` (the measured advance) and `get_bounds()` (the
outline's box). Without making a shape, `FontRegistry::measure_text` gives the
width a string would have.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/text.rs
        let tracking = (Easing::sine_in_out(0.5 - (0.5 * (2.0 * std::f64::consts::PI * seconds / 4.0).cos())) * 0.45) as f32;
        for (i, align) in [TextAlign::Left, TextAlign::Center, TextAlign::Right].into_iter().enumerate() {
            let baseline = 190.0 + (i as f32 * 110.0);
            let text = TextShape::new(SAMPLE, ANCHOR, baseline, 60.0, &fonts, TextShapeOptions { color: Some(INK), align, tracking, ..TextShapeOptions::default() }).unwrap();
            moving.add_shape(text.clone());

            // The measured advance width as a bracket, and the outline bounds as a box.
            let under = baseline + 16.0;
            let (left, w) = (text.left(), text.width());
            moving.add_shape(line(left, under, left + w, under, 2.0, ACCENT));
            moving.add_shape(line(left, under - 6.0, left, under, 2.0, ACCENT));
            moving.add_shape(line(left + w, under - 6.0, left + w, under, 2.0, ACCENT));
            let b = text.get_bounds();
            moving.add_shape(RectangleShape::new(b.x, b.y, b.width, b.height, RectangleShapeOptions { stroke_thickness: 1.0, color: Some(Color::from_rgba(120, 170, 255, 150)), ..Default::default() }).unwrap());
            label(moving, &fonts, &format!("width {w:.1}"), 1240.0, baseline, 13.0, DIM, TextAlign::Right);
        }
```

Words of growing size laid end to end, each placed after the width the registry
measured for the one before:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/text.rs
        // A row of sizes laid end to end: each placed with the width the registry measured for the one before.
        let mut x = 40.0;
        for size in [14.0f32, 22.0, 34.0, 52.0, 80.0] {
            let word = format!("{size:.0} px");
            label(moving, &fonts, &word, x, 640.0, size, INK, TextAlign::Left);
            x += fonts.measure_text(&word, size, &MeasureTextOptions::default()).unwrap() + 28.0;
        }
```

**Watch for.**
- The advance width (`width()`) and the outline bounds (`get_bounds()`) are not
  the same box: the bounds hug the ink, the width includes side bearings and
  tracking. Use the width to place the next word, the bounds to frame the ink.
- Making text fails until a font is registered in the registry the session was
  given. Every scene here shares one registry that the page filled first.
- `TextAlign::Justify` is refused for a single line.

**See also.** "Register fonts from backend bytes in one FontRegistry" in
BLUEPRINTS-Animation-SessionsLayersAndTime.md; "Show several weights of one
variable font"; the AGENT-README section TEXT: FONTS FROM BYTES, NEVER FROM THE
SYSTEM.

### Show several weights of one variable font

**Also seen in.** main.rs (the registration loop over `VARIABLE_WEIGHTS`)

**When you want this.** One variable font file should give you a thin, a regular
and a heavy style. The axis values are chosen when the font is registered, one
instance per registration, so each weight is registered under its own family
name and picked by that name when drawing.

**The shape.** The scene owns the list of weights and family names; the page
registers the variable font's bytes once per entry with
`register_font_with_variations` (in main.rs, after fetching the bytes from the
backend). The scene then draws with `TextShapeOptions::family_name` set to the
instance's name, and asks the registry for the font's axes with
`get_variation_axes`.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/text.rs
/// The weights of the variable Roboto the page registers (main.rs), with their family names.
pub const VARIABLE_WEIGHTS: [(f32, &str); 5] = [(100.0, "Roboto wght 100"), (300.0, "Roboto wght 300"), (500.0, "Roboto wght 500"), (700.0, "Roboto wght 700"), (900.0, "Roboto wght 900")];
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/text.rs
        // The variable Roboto at five weights (one registration per weight), laid end to end.
        let axes = fonts.get_variation_axes(Some(VARIABLE_WEIGHTS[0].1)).map(|axes| axes.iter().map(|a| a.to_string()).collect::<Vec<_>>().join(", ")).unwrap_or_else(|e| e);
        label(guides, fonts, &format!("variable Roboto ({axes}):"), 40.0, 696.0, 13.0, DIM, TextAlign::Left);
        let mut x = 560.0;
        for (weight, family) in VARIABLE_WEIGHTS {
            let text = format!("Weight {weight}");
            let options = TextShapeOptions { color: Some(INK), family_name: Some(family.to_string()), ..TextShapeOptions::default() };
            if let Ok(shape) = TextShape::new(&text, x, 698.0, 24.0, fonts, options) {
                x += shape.width() + 22.0;
                guides.add_shape(shape);
            }
        }
```

The registration side, in the page's loader:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/main.rs
    let variable = fonts::font_file_bytes("roboto.ttf").await.map_err(|e| format!("The variable font Roboto (roboto.ttf) could not be read from the backend: {}", e.message()))?;
    for (weight, family) in demo::text::VARIABLE_WEIGHTS {
        registry.register_font_with_variations(variable.clone(), Some(family), &[FontVariation::weight(weight)])?;
    }
```

**Watch for.**
- Without a family name override every instance answers to the font's own family
  name and the first one registered wins: give each weight its own name.
- An axis the font lacks, or a value outside its range, is refused with a message
  naming the real axes and ranges, and nothing is registered.
- `get_variation_axes` prints each axis as "wght 100..900 (default 400)"; the list
  is empty for a font that is not variable.

**See also.** "Register fonts from backend bytes in one FontRegistry" in
BLUEPRINTS-Animation-SessionsLayersAndTime.md; "Align, track and measure a line
of text"; the AGENT-README section TEXT: FONTS FROM BYTES, NEVER FROM THE SYSTEM
(VARIABLE FONTS).

### Show kerning on and off, and track text without losing kerning

**When you want this.** Headline text needs its letter spacing tuned or
animated, or you must compare kerned and plain advances. Text is kerned
whenever the font carries kerning data; `TextShapeOptions::kerning: false`
switches it off, and `tracking` (in ems) adds space between glyphs of one
shaped run, so tracked text stays kerned.

**The shape.** A small helper builds a left-aligned `TextShape` with given
tracking and kerning; `left()` and `width()` give the line's measured extent
for brackets and read-outs.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/kerning.rs
/// A left-aligned line of text with the given tracking and kerning.
#[allow(clippy::too_many_arguments)]
fn text(content: &str, x: f32, y: f32, size: f32, fonts: &FontRegistry, color: Color, tracking: f32, kerning: bool) -> TextShape {
    TextShape::new(content, x, y, size, fonts, TextShapeOptions { color: Some(color), align: TextAlign::Left, tracking, kerning, ..TextShapeOptions::default() }).unwrap()
}

/// Where a line starts after alignment, and its measured width.
fn extent(text: &TextShape) -> (f32, f32) {
    (text.left(), text.width())
}

/// The line's measured width, as the scene shows it.
fn width((_, measured): (f32, f32)) -> String {
    format!("width {measured:.1}")
}
```

Animated tracking: the line is rebuilt each frame on a layer that is cleared
first.

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/kerning.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width_px: u32, height_px: u32) {
        let fonts = self.fonts.clone();
        let tracking = (ping_pong(seconds, 4.0) * 0.35) as f32;
        let kerned = text(TRACKED, 40.0, 570.0, 58.0, &fonts, INK, tracking, true);
        let plain = text(TRACKED, 40.0, 660.0, 58.0, &fonts, DIM, tracking, false);
        let (k, p) = (extent(&kerned), extent(&plain));
        let moving = self.session.get_layer_mut("Tracked").unwrap();
        moving.clear();
        moving.add_shape(kerned);
        moving.add_shape(plain);
        bracket(moving, k, 584.0, ACCENT);
        bracket(moving, p, 674.0, DIM);
        label(moving, &fonts, &format!("tracking {tracking:.2} em"), 1240.0, 520.0, 15.0, ACCENT, TextAlign::Right);
        label(moving, &fonts, &format!("kerned {}", width(k)), 1240.0, 570.0, 15.0, ACCENT, TextAlign::Right);
        label(moving, &fonts, &format!("unkerned {}", width(p)), 1240.0, 660.0, 15.0, DIM, TextAlign::Right);
        self.session.set_time(seconds);
        self.session.render_with_background(scene, width_px, height_px);
    }
```

**See also.** "Build the still parts of a scene once and rebuild only the moving
layer each frame" in BLUEPRINTS-Animation-SessionsLayersAndTime.md; AGENT-README
"TEXT: FONTS FROM BYTES, NEVER FROM THE SYSTEM".

## Paragraphs and text blocks

### Lay out a paragraph: wrap, align and draw guides from line metrics

**When you want this.** Blocks of text - wrapped to a column, aligned left,
centre, right or justified - with guides (a box, baselines) drawn exactly
where the layout put the lines.

**The shape.** `TextLayoutEngine::layout(fonts, text, size, family,
Some(&TextLayoutOptions {...}))` (or `session.layout_text`) lays the text out
once. The result's `width()`, `height()` and `lines()` (each with `left()`,
`baseline()`, `width()`) give the guides; `TextBlockShape::new(layout, x, y,
color)` draws the text with its top-left at (x, y).

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/paragraph.rs
        let aligns = [(TextAlign::Left, "Left"), (TextAlign::Center, "Center"), (TextAlign::Right, "Right"), (TextAlign::Justify, "Justify")];
        let column_width = 270.0;
        let mut blocks = Vec::new();
        {
            let guides = session.add_layer("Guides", DIM);
            for (i, (align, name)) in aligns.iter().enumerate() {
                let (x, y) = (40.0 + i as f32 * 306.0, 140.0);
                let layout = codebrix_webgpu_animation::text::TextLayoutEngine::layout(fonts, TEXT, 20.0, None, Some(&TextLayoutOptions { max_width: Some(column_width), align: *align, line_spacing: 1.2, ..TextLayoutOptions::default() })).unwrap();
                label(guides, fonts, &format!("TextAlign.{name}"), x, 128.0, 13.0, ACCENT, TextAlign::Left);
                guides.add_shape(RectangleShape::new(x, y, layout.width(), layout.height(), RectangleShapeOptions { stroke_thickness: 1.0, color: Some(Color::from_rgba(132, 138, 164, 110)), ..RectangleShapeOptions::default() }).unwrap());
                for line in layout.lines() {
                    guides.add_shape(LineShape::new(x + line.left(), y + line.baseline(), x + line.left() + line.width(), y + line.baseline(), LineShapeOptions { stroke_thickness: 1.0, color: Some(Color::from_rgba(255, 176, 72, 90)) }).unwrap());
                }
                blocks.push(TextBlockShape::new(layout, x, y, Some(INK)).unwrap());
            }
            label(guides, fonts, "max_width animates; max_lines = 2, TextTrimming::WordEllipsis, max_height 120 with TextVerticalAlign::Center", 40.0, 470.0, 13.0, DIM, TextAlign::Left);
        }
        let text = session.add_layer("Text", INK);
        for b in blocks {
            text.add_shape(b);
        }
```

**Watch for.**
- Line breaking is the crate's own rule set: explicit line breaks, after
  spaces, after a hyphen inside a word; a word wider than the line breaks
  between characters.
- Text positions are UTF-8 byte offsets.

**See also.** AGENT-README "TEXT BLOCKS, REVEALS, STAGGERS, CAPTIONS, TEXT
ALONG A PATH".

### Limit text to a box with an ellipsis and vertical centring

**When you want this.** Text must fit a box of fixed height: a maximum number
of lines, an ellipsis after the last whole word that fits, the lines centred
vertically. The layout reports how many lines it kept and whether it cut.

**The shape.** `TextLayoutOptions` with `max_width`, `max_height`,
`max_lines`, `trimming: TextTrimming::WordEllipsis` and `vertical_align:
TextVerticalAlign::Center`. `line_count()` and `is_truncated()` answer what
happened. In the scene the box width breathes, so the text is laid out again
each frame on a layer that is cleared and refilled.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/paragraph.rs
    fn render(&mut self, seconds: f64, scene: &mut VectorScene, width: u32, height: u32) {
        let box_width = (360.0 + ping_pong(seconds, 8.0) * 820.0) as f32;
        let box_height = 120.0;
        let options = TextLayoutOptions { max_width: Some(box_width), max_height: Some(box_height), max_lines: 2, trimming: TextTrimming::WordEllipsis, vertical_align: TextVerticalAlign::Center, align: TextAlign::Center, ..TextLayoutOptions::default() };
        let layout = self.session.layout_text(TRIMMED, 26.0, None, Some(&options)).unwrap();
        let fonts = self.fonts.clone();
        let moving = self.session.get_layer_mut("Box").unwrap();
        moving.clear();
        moving.add_shape(RectangleShape::new(40.0, 500.0, box_width, box_height, RectangleShapeOptions { stroke_thickness: 1.0, color: Some(Color::from_rgba(255, 255, 255, 14)), is_filled: true, corner_radius: 10.0 }).unwrap());
        moving.add_shape(RectangleShape::new(40.0, 500.0, box_width, box_height, RectangleShapeOptions { stroke_thickness: 1.5, color: Some(ACCENT), is_filled: false, corner_radius: 10.0 }).unwrap());
        let (lines, truncated) = (layout.line_count(), layout.is_truncated());
        moving.add_shape(TextBlockShape::new(layout, 40.0, 500.0, Some(INK)).unwrap());
        label(moving, &fonts, &format!("MaxWidth {box_width:.0}   lines {lines}   truncated {}", if truncated { "yes" } else { "no" }), 40.0, 650.0, 14.0, ACCENT, TextAlign::Left);
        self.session.set_time(seconds);
        self.session.render_with_background(scene, width, height);
    }
```

**Watch for.** The layout is made fresh each frame because the box width
changes; text that does not change belongs in a layout made once in the
constructor.

**See also.** "Build the still parts of a scene once and rebuild only the moving
layer each frame" in BLUEPRINTS-Animation-SessionsLayersAndTime.md; "Lay out a
paragraph: wrap, align and draw guides from line metrics".

### Outline text with clean contours by merging glyph overlaps

**When you want this.** Outlined text in a font whose glyphs are drawn with
overlapping contours shows lines where strokes cross. `set_merge_overlaps(true)`
on a `TextBlockShape` merges each glyph's contours before it is filled and
outlined.

**The shape.** `session.layout_text` lays the text out once; two
`TextBlockShape::with_stroke` blocks over the same layout show the difference.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/path_combine.rs
        // Outlined text: the font's overlapping contours, and merged.
        let text = session.layout_text("HEAT WAVE", 70.0, None, None).unwrap();
        let stroke = || PathStrokeStyle::new(3.0, PathStrokeStyleOptions::default()).unwrap();
        session.draw_shape(TextBlockShape::with_stroke(text.clone(), 40.0, 618.0, Some(stroke()), TextBlockStrokeOptions { stroke_color: Some(INK), ..TextBlockStrokeOptions::default() }).unwrap());
        let mut merged = TextBlockShape::with_stroke(text, 680.0, 618.0, Some(stroke()), TextBlockStrokeOptions { stroke_color: Some(INK), ..TextBlockStrokeOptions::default() }).unwrap();
        merged.set_merge_overlaps(true);
        session.draw_shape(merged);
```

**Watch for.** Merging is done when it is switched on; do it when the page
loads, not in a frame.

### Outline text outside the glyphs, and fill it with a gradient

**When you want this.** Display text with an outline that does not eat into
the letters, or gradient-filled letters with a light rim.
`TextBlockShape::with_stroke` takes a stroke style and `TextBlockStrokeOptions`
(stroke colour, fill colour or fill); `set_stroke_placement(Outside)` keeps the
stroke outside the glyphs, which also hides lines where a glyph's contours
overlap.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/outlined_text.rs
        let outline = session.layout_text("OUTLINE", 100.0, None, None).unwrap();
        let mut stroked = TextBlockShape::with_stroke(outline, 40.0, 136.0, Some(style(5.0)), TextBlockStrokeOptions { stroke_color: Some(INK), ..TextBlockStrokeOptions::default() }).unwrap();
        stroked.set_stroke_placement(TextStrokePlacement::Outside);
        session.draw_shape(stroked);
        let gradient = session.layout_text("Gradient", 100.0, None, None).unwrap();
        let fill = LinearGradientFill::from_colors(PointF::new(680.0, 150.0), PointF::new(1120.0, 250.0), Color::from_rgb(255, 176, 72), Color::from_rgb(236, 90, 160)).unwrap();
        let round = PathStrokeStyle::new(8.0, PathStrokeStyleOptions { cap: PathStrokeCap::Round, join: PathStrokeJoin::Round, ..PathStrokeStyleOptions::default() }).unwrap();
        let mut filled = TextBlockShape::with_stroke(gradient, 680.0, 136.0, Some(round), TextBlockStrokeOptions { stroke_color: Some(Color::from_rgb(250, 240, 255)), fill_color: None, fill: Some(fill.into()) }).unwrap();
        filled.set_stroke_placement(TextStrokePlacement::Outside);
        session.draw_shape(filled);
```

## Reveals and staggers

### Type text out one character at a time with a caret

**When you want this.** A typewriter effect: characters appear one by one at
a steady rate, and a blinking caret sits after the last one shown.

**The shape.** `session.layout_text` gives the layout (an `Rc`);
`session.draw_text_block` draws it and returns its id. A float track from 0 to
the layout's `cluster_count()` bound to `AnimatedProperty::RevealCount` reveals
the clusters. The caret is an `AnimatedShape` that evaluates the same track and
places a bar from the next cluster's `bounds()` (or after the last line).

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/typewriter.rs
fn caret(layout: &TextLayoutResult, count: f32, seconds: f64) -> Option<DrawingShape> {
    if (seconds * 2.0) as i64 % 2 == 1 {
        return None;
    }
    let clusters = layout.clusters();
    let shown = (count.floor().max(0.0) as usize).min(clusters.len());
    let b = if shown < clusters.len() {
        clusters[shown].bounds()
    } else {
        let last = &layout.lines()[layout.line_count() - 1];
        RectangleF::new(last.left() + last.width(), last.top(), 0.0, last.height())
    };
    Some(fill_rect(40.0 + b.x, 150.0 + b.y + b.height * 0.12, 3.0, b.height * 0.8, Some(ACCENT), 0.0).into())
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/typewriter.rs
        let column = |spacing: f32| TextLayoutOptions { max_width: Some(560.0), line_spacing: spacing, ..TextLayoutOptions::default() };
        // The typewriter: one more character every 1/24 s, and a caret after the last one shown.
        let typed_layout = session.layout_text(TYPED, 30.0, None, Some(&column(1.2))).unwrap();
        let typed = session.draw_text_block(typed_layout.clone(), 40.0, 150.0, Some(INK)).unwrap();
        let n = typed_layout.cluster_count();
        let typing = floats(&[(0.3, 0.0, L), (0.3 + n as f64 / 24.0, n as f32, L)]);
        session.animations_mut().bind(typed, AnimatedProperty::RevealCount, typing.clone()).unwrap();
        let caret_layout: Rc<TextLayoutResult> = typed_layout;
        session.draw_shape(AnimatedShape::new(move |t| caret(&caret_layout, typing.evaluate(t).unwrap_or(0.0), t), 0.0));
```

**Watch for.** Spaces are clusters too and take their turn in the count.

### Fade words in with a soft reveal

**When you want this.** Text appears word by word, each word fading in over
the ones before it rather than popping. Set the block's reveal unit to words
and give the reveal a softness (in units), then bind `RevealFraction` from 0
to 1.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/typewriter.rs
        // Words fading in.
        let faded_layout = session.layout_text(FADED, 30.0, None, Some(&column(1.2))).unwrap();
        let mut faded = TextBlockShape::new(faded_layout, 680.0, 150.0, Some(Color::from_rgb(140, 200, 255))).unwrap();
        faded.set_reveal_unit(TextUnit::Word);
        faded.set_reveal_softness(2.0).unwrap();
        let faded = session.draw_shape(faded);
        session.animations_mut().bind(faded, AnimatedProperty::RevealFraction, floats(&[(0.5, 0.0, L), (4.5, 1.0, EasingKind::SineInOut)])).unwrap();
```

### Stagger words or lines into place

**When you want this.** Words rise and grow into place one after another, or
lines slide in from the side. A text block splits into pieces (characters,
words or lines), each its own element, and one call binds a staggered
entrance to all of them.

**The shape.** `TextBlockShape::create_piece_group(TextUnit::Word)` returns a
group of piece blocks; take the children's ids before drawing the group, then
`session.animations_mut().bind_stagger(&ids, Some(&StaggerOptions {...}))`.
The options give the start time, the interval between pieces, each piece's
duration and easing, and where it comes from (offset, scale).

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/typewriter.rs
        // Words as pieces, each rising and growing into place.
        let staggered_layout = session.layout_text(STAGGERED, 40.0, None, Some(&column(1.15))).unwrap();
        let words = TextBlockShape::new(staggered_layout, 40.0, 440.0, Some(ACCENT)).unwrap().create_piece_group(TextUnit::Word);
        let word_ids: Vec<_> = words.get_children().iter().map(|c| c.id()).collect();
        session.draw_shape(words);
        let rise = StaggerOptions { start_time: 1.0, interval: 0.18, duration: 0.7, easing: EasingKind::BackOut, from_offset: PointF::new(0.0, 40.0), from_scale: 0.4, ..StaggerOptions::default() };
        session.animations_mut().bind_stagger(&word_ids, Some(&rise)).unwrap();
        // Lines as pieces, sliding in.
        let line_layout = session.layout_text(LINES, 36.0, None, Some(&TextLayoutOptions { line_spacing: 1.25, ..TextLayoutOptions::default() })).unwrap();
        let lines = TextBlockShape::new(line_layout, 680.0, 440.0, Some(INK)).unwrap().create_piece_group(TextUnit::Line);
        let line_ids: Vec<_> = lines.get_children().iter().map(|c| c.id()).collect();
        session.draw_shape(lines);
        let slide = StaggerOptions { start_time: 1.5, interval: 0.6, duration: 0.9, easing: EasingKind::CubicOut, from_offset: PointF::new(-120.0, 0.0), ..StaggerOptions::default() };
        session.animations_mut().bind_stagger(&line_ids, Some(&slide)).unwrap();
```

**Watch for.**
- `StaggerOrder` (Forward, Reverse, CenterOut) chooses the order; the options
  are checked before anything is bound.
- `StaggerTracks::create` / `state_at(t)` give the same values without a
  session.

## Captions

### Burn captions from an SRT file into the frame

**When you want this.** Subtitles or captions belong in the animation itself:
timed cues from an SRT (or WebVTT) file, wrapped, on a rounded box, stacked
when two overlap. The crate parses the text; the application supplies it.

**The shape.** The SRT text comes from the backend at start-up (a slot filled
by `set_backend_captions`). `CaptionTrack::parse_srt` reads it.
`CaptionPresenter::new(track, fonts, layout, style)` lays cues out; by default
captions sit against the frame, kept a margin from its edges. This scene opts
in to placing them inside a broadcast title-safe guide with
`.with_placement(CaptionPlacement::from_guide(...))`, then
`session.draw_captions_with(presenter)` adds one animated shape that shows the
cues active at the session's time. The safe area is drawn dashed so the
placement is visible.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/captions.rs
    pub fn new(fonts: &FontRegistry) -> CaptionScene {
        let header = create_frame_session(fonts, TITLE, DESCRIPTION);
        // The "video": everything below the header, with its own frame, safe area and captions.
        let frame = (FRAME_WIDTH, FRAME_HEIGHT - CONTENT_TOP as u32);
        let (fw, fh) = (frame.0 as f32, frame.1 as f32);
        let mut session = create_session(frame.0, frame.1, BACKDROP, fonts);
        let guide = SafeAreaGuides::broadcast_title_safe();
        let layout = DrawingLayout::from_guide(frame, Some(&guide), DrawingLayoutGuideOptions::default()).unwrap();
        let picture = session.add_layer("Picture", INK);
        let sky = LinearGradientFill::from_colors(PointF::new(0.0, 0.0), PointF::new(0.0, fh), Color::from_rgb(40, 60, 110), Color::from_rgb(200, 110, 90)).unwrap();
        picture.add_shape(RectangleShape::with_fill(0.0, 0.0, fw, fh, sky.into(), 0.0).unwrap());
        picture.add_shape(fill_rect(0.0, 470.0, fw, fh - 470.0, Some(Color::from_rgb(30, 34, 52)), 0.0));
        let glow = RadialGradientFill::from_colors(PointF::new(0.0, 0.0), 60.0, Color::from_rgb(255, 236, 170), Color::from_rgba(255, 200, 120, 0)).unwrap();
        let sun = picture.add_element(CircleShape::with_fill(0.0, 0.0, 60.0, glow.into()).unwrap());
        session.animations_mut().bind(sun, AnimatedProperty::Position, points(&[(0.0, 200.0, 330.0, EasingKind::Linear), (8.0, 1080.0, 150.0, EasingKind::SineInOut)])).unwrap();
        // The safe area the captions are placed in, dashed.
        let safe = layout.safe_area();
        let dashes = PathStrokeStyle::new(1.5, PathStrokeStyleOptions { cap: PathStrokeCap::Butt, join: PathStrokeJoin::Miter, miter_limit: 4.0, dash_pattern: Some(vec![8.0, 6.0]), dash_offset: 0.0, ..Default::default() }).unwrap();
        let guide_layer = session.add_layer("Guide", INK);
        guide_layer.add_shape(PathShape::with_style(PathGeometry::rectangle(safe), dashes, Some(Color::from_rgba(255, 255, 255, 120)), None, None));
        label(guide_layer, fonts, "BroadcastTitleSafe (opt-in placement; the default is the frame)", safe.x + 8.0, safe.y + 22.0, 13.0, Color::from_rgba(255, 255, 255, 160), TextAlign::Left);
        session.add_layer("Captions", INK);
        let track = CaptionTrack::parse_srt(&backend_captions()).unwrap_or_else(|_| CaptionTrack::parse_srt("").unwrap());
        let style = CaptionStyle { size: 32.0, ..CaptionStyle::default() };
        let placement = CaptionPlacement::from_guide(frame, &guide, DrawingLayoutGuideOptions::default()).unwrap();
        let presenter = CaptionPresenter::new(track, fonts, DrawingLayout::new(frame).unwrap(), Some(style)).unwrap().with_placement(placement);
        let shown = session.draw_captions_with(presenter);
        if let Some(e) = session.find_element_mut(shown) {
            e.set_is_safe_area_checked(true);
        }
        CaptionScene { header, session }
    }
```

**Watch for.**
- Without the opt-in, use `session.draw_captions(track, layout, style)`; the
  captions then sit against the frame, not a safe area.
- The crate reads no files: fetch the caption text and parse it.
- A parse failure falls back to an empty track here, so a bad file shows no
  captions rather than failing the page.

**See also.** "Draw a second session into part of the frame" in
BLUEPRINTS-Animation-SessionsLayersAndTime.md; AGENT-README "TEXT BLOCKS,
REVEALS, STAGGERS, CAPTIONS, TEXT ALONG A PATH" and "SAFE AREAS".
