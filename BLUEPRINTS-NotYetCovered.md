# CodeBrix.WebPlatform.WebGpu Blueprints: Not yet covered by a sample

This file lists the topics that the GraphicsDemo application does not
demonstrate yet, so a reader looking for one of them knows the gap is known
rather than hidden in another file. It holds no recipes. Where the
repository's AGENT-README documents a topic, the item names its section.

This file is one of the CodeBrix.WebPlatform.WebGpu blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Related blueprints

- [BLUEPRINTS-GpuSetupAndSurfaces.md](BLUEPRINTS-GpuSetupAndSurfaces.md) - what the sample does show of the canvas host, its layers and the clock
- [BLUEPRINTS-DrawingAndShaders.md](BLUEPRINTS-DrawingAndShaders.md) - the pipelines, textures and GPU text the sample does show
- [BLUEPRINTS-ScenesAndModels.md](BLUEPRINTS-ScenesAndModels.md) - the models, clips and cameras the sample does show
- [BLUEPRINTS-LightingAndEffects.md](BLUEPRINTS-LightingAndEffects.md) - the lights, shadows and water the sample does show
- [BLUEPRINTS-Animation-SessionsLayersAndTime.md](BLUEPRINTS-Animation-SessionsLayersAndTime.md) - the closest material on the Animation crate's model and clock
- [BLUEPRINTS-Animation-PaintingWithStrokeSets.md](BLUEPRINTS-Animation-PaintingWithStrokeSets.md) - the painting, colour sources and plans the sample does show

---

## Not yet covered by a sample

**The canvas host and the clock**

- A canvas that stops drawing while its clock is paused and draws again only
  when asked (`idle_when_paused`, `layers.request_redraw()`) (the AGENT-README
  section THE CANVAS HOST documents it).
- The page's device let go when the visitor leaves by a full page load and the
  browser keeps the page for its Back button (`when_page_hides`,
  `HiddenPage`) (the AGENT-README section THE MEMORY ON THE GRAPHICS CARD, AND
  LETTING IT GO documents it).
- A canvas inside a scrolling page that takes the wheel only where a layer
  wants it, and leaves the rest of the turn to the page (`claims_wheel`) (the
  AGENT-README section THE CANVAS HOST documents it).
- Double taps and double clicks (`tap_options`, the pointer's `tap_count`)
  (the AGENT-README section THE CANVAS HOST documents it).
- One layer running at its own pace on the shared clock, a layer inserted at
  a chosen place in the stack, and a named point removed again
  (`layers.set_time_scale`, `layers.insert`, `remove_point`) (the AGENT-README
  section LAYERS AND THE CLOCK documents it).
- A canvas clock that follows or controls the platform's shared timeline, with
  sounds played at the clock's points and a layer that reads their analysis
  (`set_follows_timeline`, `set_controls_timeline`, `play_sound_at_point`) (the
  AGENT-README section LAYERS AND THE CLOCK documents it, under THE SHARED
  TIMELINE).
- A canvas that fills the window or a resizable box rather than a fixed size,
  keeping the scene's proportions (the AGENT-README sections THE CANVAS HOST
  and THE SURFACE'S SIZE document it).
- Drawing frames with no canvas at all, into a texture of the application's
  own, for stills or a program with no window (`OffscreenRenderer`,
  `begin_frame_on`) (the AGENT-README section DRAWING WITHOUT A CANVAS
  documents it).

**Pictures and text without the Animation crate**

- Decoding PNG and JPEG files into pixels and textures for the graphics crate
  (`decode_png`, `decode_jpeg`, `create_texture_from_png`,
  `create_texture_from_image`); every texture of the graphics frontend is made
  in code or arrives inside a glTF file (the AGENT-README sections IMAGES: PNG
  AND JPEG FILES TO PIXELS and THE CONTEXT document it).
- Shaping and measuring text yourself, and reading or rasterising one glyph's
  outline (`shape_text`, `glyph_outline`, `rasterize_glyph`) (the AGENT-README
  section TEXT: FONTS FROM BYTES, SHAPING, MEASURING AND A GLYPH ATLAS
  documents it).
- Shrinking a paragraph until it fits its box (`fit_paragraph`) (the
  AGENT-README section TEXT: FONTS FROM BYTES, SHAPING, MEASURING AND A GLYPH
  ATLAS documents it).

**The graphics crate**

- Pipelines with a stencil buffer (`with_stencil`, `set_stencil_reference`)
  (the AGENT-README sections PIPELINES and FRAMES, AND THE CANVAS: THE GRAPHICS
  ARE A LAYER document it).
- Swapping or moving a model's textures while it runs
  (`set_material_texture`, `set_material_texture_transform`,
  `set_material_texture_override`), and emissive light taken from vertex
  colours (`emissive_vertex_color`) (the AGENT-README section MODELS: MODEL
  DATA, MODEL, INSTANCES AND THE MODEL RENDERER documents it).
- Reading an application's own data from a glTF file's node extras, and
  checking the extensions a file requires (`node_extras`,
  `extensions_required`) (the AGENT-README section MODELS: MODEL DATA, MODEL,
  INSTANCES AND THE MODEL RENDERER documents it).
- Posing a model's nodes and morph weights by hand rather than from a clip
  (`begin_pose_edit`, `set_local_transform`, `set_morph_weight`) (the
  AGENT-README section ANIMATION PLAYBACK, SKINNING AND MORPH TARGETS documents
  it).
- Reacting when a model's clip finishes or loops, and pausing one clip of
  several (`finished_this_update`, `looped_this_update`, `set_paused`) (the
  AGENT-README section ANIMATION PLAYBACK, SKINNING AND MORPH TARGETS documents
  it).
- Sun shadows in cascades over a large scene (`SunShadowSettings::with_cascades`)
  (the AGENT-README section MODELS: MODEL DATA, MODEL, INSTANCES AND THE MODEL
  RENDERER documents it, under THE SUN'S SHADOW).
- Water with a shaped shoreline (`WaterMask`, `WaterCoverage`), flowing water,
  and water that reflects an environment of its own
  (`set_reflection_environment`) (the AGENT-README section WATER documents it).

**The Animation crate**

- Easing curves of your own (`CubicBezierEasing::new`, `Easing::back_out_with`)
  and a property bound to a function of the time instead of keyframes
  (`bind_callback`) (the AGENT-README section THE ANIMATION MODEL: TRACKS,
  BINDINGS, TRANSFORMS, GROUPS, TIME WINDOWS, CAMERA, LAYOUT documents it).
- Cleaning paths up and combining many at once (`simplify`, `reduce_points`,
  `PathGeometry::combine_all`) (the AGENT-README section PATH COMBINING AND
  PATH QUERIES documents it).
- Rolling an element along a path with `bind_roll_along_path`, and trains of
  shapes other than letters (`bind_train_along_path`) (the AGENT-README section
  ROLLING AND TRAINS ALONG PATHS documents it).
- Pictures inside an SVG document fed by the application, and an SVG part's
  bounds or a point of it bound to another element (`image_requests`,
  `set_image_href`, `get_part_bounds`, `bind_part_point`) (the AGENT-README
  section SVG DOCUMENTS: PARTS, AND THE DOCUMENT'S OWN ANIMATION (SMIL, CSS)
  documents it).
- A Lottie animation that plays once and holds (`is_finished`), and Lottie
  content drawn by the application's own code from its draw list
  (`draw_list`) (the AGENT-README section LOTTIE ANIMATIONS documents it).
- The backdrop coverage text is drawn against, set explicitly
  (`set_text_backdrop`), and the text rendering chosen per element
  (`set_text_rendering`) (the AGENT-README section COVERAGE TEXT: CRISP SMALL
  TEXT ON WHOLE DEVICE PIXELS documents it).
- Blurring, blooming and compositing pixel planes exactly on the CPU, for
  stills (`gaussian_blur`, `create_bloom`, `composite_over`) (the AGENT-README
  section MASKS AND EFFECTS documents it).
- A picture whose pixels change in place, such as a video frame, as a colour
  source for stroke sets (`LivePicture`) (the AGENT-README section LIVE COLOUR
  SOURCES AND PICTURE TARGETS documents it).
- Finer control of a painting's plan: a detail map from a picture's edges with
  options, strokes ordered by a key, a stage's profile, and per-stroke weights
  of each stroke's own colour (`DetailMap::from_picture_edges_with`,
  `StrokeOrder::Key`, `PaintingStage::with_profile`, `with_own_weights`) (the
  AGENT-README sections PLANNING A PAINTING: DIRECTION FIELDS, DETAIL MAPS,
  STROKE LAYOUT, THE PAINTING TIMELINE and LIVE COLOUR SOURCES AND PICTURE
  TARGETS document it).
- Water that follows a moving layer, water heights taken from a picture
  target, and where the ripples gather light (`follows_layer`,
  `WaterSource::Target`, `RippleField::focus_at`) (the AGENT-README section
  WATER: THE RIPPLE FIELD, CAUSTICS, REFRACTION AND REFLECTION documents it).
- Keeping a large drawing within budget: render targets sized to the drawing,
  a culling rectangle, and the geometry cache's budget
  (`set_content_sized_targets`, `SessionRenderOptions::cull`,
  `set_geometry_cache_budget`) (the AGENT-README sections PUTTING IT ON A
  CANVAS, RENDER-TIME LOOKS: BLEND, OPACITY, PAINT, EFFECTS, AND WIPES BETWEEN
  RENDERS, and WHAT THE RENDERER DOES AND COSTS document it).

Several GPU subjects that GraphicsDemo does not show are taught in the
CodeBrix.WebPlatform repository's blueprints, from that repository's samples
and illustrative examples: noticing a lost device, asking for WebGPU before
any GPU code is downloaded, a canvas that draws only while it is in view, an
animation that starts on its poster frame when the visitor prefers reduced
motion, and a 3D view kept wide enough on a tall phone screen. Framework-level
subjects - client-side routing, file sources and streamed files, sign-in,
hubs, code splitting and deployment - are subjects of the same repository's
blueprints.
