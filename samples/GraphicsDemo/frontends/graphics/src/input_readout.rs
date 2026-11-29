//! The input read-out layer of the "Layers" scene: a layer that DRAWS NOTHING and only watches
//! the canvas's input and frames, so that the page can show what the canvas host hands every
//! layer - the modifier keys of a key event, the browser's own movement values of a move and
//! whether the pointer is locked (with the movement added up while it is), whether a release was
//! a cancel, and the animation-frame timestamp of each frame, with the frame's surface size, the
//! canvas's displayed (CSS) size and the surface's scale within the device's largest texture. It knows nothing of the other
//! layers. The keys it CLAIMS are not its own business either: the triangle claims Page Up and
//! Page Down (triangle.rs); this layer only reports.

use codebrix_webgpu::{CanvasFrame, CanvasInput, CanvasRenderer, ModifierKeys};
use dioxus::prelude::*;

/// What the page shows about the input and the frames.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InputSeen {
    /// The last key event: "down" or "up", its key, its physical code, its repeat flag and its
    /// modifier keys.
    pub key: Option<(&'static str, String, String, bool, ModifierKeys)>,
    /// The browser's own movement of the last move.
    pub movement: (f64, f64),
    /// Whether the pointer was locked at the last move.
    pub locked: bool,
    /// The movement added up over the moves made while the pointer was locked.
    pub locked_total: (f64, f64),
    /// The number of moves seen while the pointer was locked.
    pub locked_moves: u64,
    /// Releases seen (cancels included).
    pub releases: u64,
    /// Cancels seen (a `PointerUp` with `cancelled` true).
    pub cancels: u64,
    /// Whether the last release was a cancel.
    pub last_cancelled: Option<bool>,
}

/// The frame timestamps the page shows (kept apart from the input, since they change every frame).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameStamp {
    /// The last frame's animation-frame timestamp, in milliseconds.
    pub timestamp_ms: f64,
    /// The interval from the frame before, in milliseconds (0 for the first).
    pub interval_ms: f64,
    /// The surface's size in pixels.
    pub surface: (u32, u32),
    /// The canvas's displayed size in CSS pixels.
    pub css: (f64, f64),
    /// Surface pixels per device pixel (1 unless the surface was made smaller to fit the device).
    pub surface_scale: f64,
}

/// Watches the input and the frames.
pub struct InputReadout {
    seen: Signal<InputSeen>,
    stamp: Signal<FrameStamp>,
}

impl InputReadout {
    /// A layer that writes what it sees into `seen` and the frames' timestamps into `stamp`.
    pub fn new(seen: Signal<InputSeen>, stamp: Signal<FrameStamp>) -> InputReadout {
        InputReadout { seen, stamp }
    }
}

impl CanvasRenderer for InputReadout {
    fn render(&mut self, frame: &mut CanvasFrame<'_>) {
        let previous = self.stamp.peek().timestamp_ms;
        let interval_ms = if previous > 0.0 { frame.info.timestamp_ms - previous } else { 0.0 };
        let info = frame.info;
        self.stamp.set(FrameStamp { timestamp_ms: info.timestamp_ms, interval_ms, surface: (info.width, info.height), css: (info.css_width, info.css_height), surface_scale: info.surface_scale });
    }

    fn input(&mut self, input: &CanvasInput) {
        let mut seen = self.seen.peek().clone();
        match input {
            CanvasInput::KeyDown { key, code, repeat, modifiers, .. } => seen.key = Some(("down", key.clone(), code.clone(), *repeat, *modifiers)),
            CanvasInput::KeyUp { key, code, modifiers, .. } => seen.key = Some(("up", key.clone(), code.clone(), false, *modifiers)),
            CanvasInput::PointerMove { movement_x, movement_y, pointer_locked, .. } => {
                seen.movement = (*movement_x, *movement_y);
                seen.locked = *pointer_locked;
                if *pointer_locked {
                    seen.locked_total = (seen.locked_total.0 + movement_x, seen.locked_total.1 + movement_y);
                    seen.locked_moves += 1;
                }
            }
            CanvasInput::PointerUp { cancelled, .. } => {
                seen.releases += 1;
                if *cancelled {
                    seen.cancels += 1;
                }
                seen.last_cancelled = Some(*cancelled);
            }
            _ => return,
        }
        self.seen.set(seen);
    }
}

/// The modifier keys as the page writes them ("Shift+Ctrl", or "none").
pub fn modifier_names(modifiers: ModifierKeys) -> String {
    let names: Vec<&str> = [(modifiers.shift, "Shift"), (modifiers.ctrl, "Ctrl"), (modifiers.alt, "Alt"), (modifiers.meta, "Meta")].into_iter().filter(|(held, _)| *held).map(|(_, name)| name).collect();
    if names.is_empty() {
        "none".to_string()
    } else {
        names.join("+")
    }
}
