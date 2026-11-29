//! The input the canvas host hands to a renderer: pointer, wheel and key events from Dioxus's own
//! event handlers, in the canvas's CSS pixels (0,0 at its top-left corner). Every pointer event
//! carries the browser's pointer id, so that a renderer can follow several fingers at once (a
//! pinch), and says which buttons are down ([`PointerButton`], [`PointerButtons`]), what kind of
//! pointer it is ([`PointerKind`]) and which modifier keys are held ([`ModifierKeys`]), so that a
//! renderer can tell a right-button or a Shift drag from a plain one. Key events carry the
//! modifier keys too, a move carries the browser's own movement values (which keep counting under
//! pointer lock), a release says whether the browser cancelled the pointer, and a layer can CLAIM
//! keys by their physical code ([`KeyClaims`], `CanvasRenderer::claims_key`) so that the canvas
//! keeps them from the page.

use dioxus::html::geometry::WheelDelta;
use dioxus::html::input_data::{MouseButton, MouseButtonSet};
use dioxus::html::Modifiers;

/// Pixels per line and per page when the browser reports the wheel in lines or pages.
const PIXELS_PER_LINE: f64 = 16.0;
const PIXELS_PER_PAGE: f64 = 400.0;

/// One input event on the canvas. Match every variant with `..` (`CanvasInput::KeyDown { key, ..
/// }`): the events gain fields as the crate grows (the key events gained `code`, `repeat` and
/// `modifiers`, `PointerMove` gained `movement_x`, `movement_y` and `pointer_locked`, `PointerUp`
/// gained `cancelled`). A cancelled pointer is a `PointerUp` with `cancelled: true`, not a variant
/// of its own, so that a match that names every variant keeps compiling.
#[derive(Clone, Debug, PartialEq)]
pub enum CanvasInput {
    /// A pointer (mouse button, pen or finger) went down on the canvas. The canvas captures the
    /// pointer until it goes up, so a drag that leaves the canvas still arrives. A second mouse
    /// button pressed while one is already down reaches the canvas as a `PointerMove` whose
    /// `buttons` changed (the browser sends no second pointer-down for the same pointer).
    PointerDown {
        /// Position from the canvas's left edge.
        x: f64,
        /// Position from the canvas's top edge.
        y: f64,
        /// The browser's pointer id.
        pointer_id: i32,
        /// The button that went down (the primary one for a finger or a pen's tip). Not in C#.
        button: PointerButton,
        /// Every button down now, this one included. Not in C#.
        buttons: PointerButtons,
        /// Mouse, pen or touch. Not in C#.
        kind: PointerKind,
        /// The modifier keys held. Not in C#.
        modifiers: ModifierKeys,
        /// The press's place in a series of quick presses at one place: 1 for a single press,
        /// 2 for the second press of a double-click or a double tap, 3 for a triple (the canvas's
        /// `tap_options` say how quick and how near, [`TapOptions`](crate::TapOptions)). Not in
        /// C#.
        tap_count: u32,
    },
    /// A pointer moved over the canvas (or anywhere, while captured).
    PointerMove {
        /// Position from the canvas's left edge.
        x: f64,
        /// Position from the canvas's top edge.
        y: f64,
        /// How far THIS pointer moved to the right since its last move of the same press (0 when
        /// no button is down). Each pointer is tracked on its own, so two fingers on a touch
        /// screen each report their own distances.
        dx: f64,
        /// How far this pointer moved down since its last move of the same press (0 when no
        /// button is down).
        dy: f64,
        /// Whether a button (or the finger or pen) is down: true while dragging (the same as
        /// `!buttons.is_empty()`).
        pressed: bool,
        /// The browser's pointer id (the same as its `PointerDown`'s): two fingers have two ids.
        pointer_id: i32,
        /// Every button down now (which buttons drag). Not in C#.
        buttons: PointerButtons,
        /// Mouse, pen or touch. Not in C#.
        kind: PointerKind,
        /// The modifier keys held now. Not in C#.
        modifiers: ModifierKeys,
        /// The browser's own movement since this pointer's previous move event (its `movementX`),
        /// whether or not a button is down. Unlike `dx`, which comes from the positions, it keeps
        /// counting under POINTER LOCK, where the position stands still - the value for relative
        /// mouse look. In the browser's units: CSS pixels in most browsers, device pixels in some
        /// (Chrome on a screen scaled by the system). 0 where the browser gives none. Not in C#.
        movement_x: f64,
        /// The browser's own movement down since this pointer's previous move event (its
        /// `movementY`; see `movement_x`). Not in C#.
        movement_y: f64,
        /// True while the page's pointer is locked (the Pointer Lock API: the page called
        /// `requestPointerLock` and the browser hides the pointer and keeps it in place). The
        /// canvas receives the moves under a lock only when the CANVAS is the locked element. Not in
        /// C#.
        pointer_locked: bool,
    },
    /// A pointer went up, or the browser cancelled it (`cancelled`: a touch taken over by a
    /// gesture of the browser's, a pen that left its range, the page losing the pointer).
    PointerUp {
        /// Position from the canvas's left edge.
        x: f64,
        /// Position from the canvas's top edge.
        y: f64,
        /// The browser's pointer id.
        pointer_id: i32,
        /// The button that went up ([`PointerButton::Other`] when the browser cancelled the
        /// pointer). Not in C#.
        button: PointerButton,
        /// The buttons still down (empty when the last one went up). Not in C#.
        buttons: PointerButtons,
        /// Mouse, pen or touch. Not in C#.
        kind: PointerKind,
        /// The modifier keys held. Not in C#.
        modifiers: ModifierKeys,
        /// True when the browser CANCELLED the pointer (its `pointercancel`) instead of the pointer
        /// going up: the press ended without a release, so it is no click, tap or drop - end the
        /// drag and act on nothing. `button` is then [`PointerButton::Other`]. Not in C#.
        cancelled: bool,
    },
    /// The wheel turned over the canvas: positive `delta_y` is towards the visitor ("scroll
    /// down"), in CSS pixels. The page does not scroll (nor, with Ctrl, zoom) while a layer CLAIMS
    /// the turn ([`CanvasRenderer::claims_wheel`](crate::CanvasRenderer::claims_wheel); by default
    /// every layer does).
    Wheel {
        /// Horizontal distance.
        delta_x: f64,
        /// Vertical distance.
        delta_y: f64,
        /// Where the pointer was over the canvas, CSS pixels from its top left. Not in C#.
        x: f64,
        /// Where the pointer was over the canvas, CSS pixels from its top left. Not in C#.
        y: f64,
        /// The modifier keys held (Ctrl + wheel is the browser's page zoom unless claimed). Not
        /// in C#.
        modifiers: ModifierKeys,
    },
    /// A key went down while the canvas has the focus (it takes the focus when clicked) - also
    /// again and again while it is held, with `repeat` true.
    KeyDown {
        /// The key's value, as the browser names it ("ArrowLeft", "a", "A", "+", " "): what the
        /// key MEANS on the visitor's keyboard layout, with Shift applied - for showing a key and
        /// for typed text.
        key: String,
        /// The PHYSICAL key position, as the browser names it ("KeyW", "KeyA", "ArrowLeft",
        /// "Space", "ShiftLeft", "Digit1"): the same key on every layout and with any modifier -
        /// for bindings such as W-A-S-D, which then sit under the same fingers on an AZERTY or a
        /// Dvorak keyboard. "Unidentified" when the browser does not name it. Not in C#.
        code: String,
        /// True when the browser sent this press because the key is HELD (its auto-repeat),
        /// false for the first press. Not in C#.
        repeat: bool,
        /// The modifier keys held, as the browser reports them with the press (a modifier key's
        /// own press includes itself: "ShiftLeft" going down has `shift` true). Not in C#.
        modifiers: ModifierKeys,
    },
    /// A key went up while the canvas has the focus.
    KeyUp {
        /// The key's value, as the browser names it.
        key: String,
        /// The physical key position, as the browser names it (as on [`CanvasInput::KeyDown`]).
        /// Not in C#.
        code: String,
        /// The modifier keys held, as the browser reports them with the release (a modifier key's
        /// own release no longer includes itself). Not in C#.
        modifiers: ModifierKeys,
    },
}

/// One button of a pointer, as the browser numbers them (its `button` value). Not in C#.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PointerButton {
    /// The primary button: a mouse's left button (its right one when the visitor swapped them),
    /// a finger touching, a pen's tip.
    Primary,
    /// The secondary button: a mouse's right button, a pen's barrel button.
    Secondary,
    /// The middle button: a mouse's wheel pressed.
    Middle,
    /// The fourth button, usually "back".
    Back,
    /// The fifth button, usually "forward".
    Forward,
    /// No button, or one the browser numbers beyond the fifth (a cancelled pointer, a pen's
    /// eraser).
    Other,
}

/// The set of buttons down, with the browser's own bits (its `buttons` value): primary 1,
/// secondary 2, middle 4, back 8, forward 16. Not in C#.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PointerButtons(u8);

impl PointerButtons {
    /// No button down.
    pub const NONE: PointerButtons = PointerButtons(0);
    /// The primary button (left mouse button, finger, pen tip).
    pub const PRIMARY: PointerButtons = PointerButtons(1);
    /// The secondary button (right mouse button, pen barrel).
    pub const SECONDARY: PointerButtons = PointerButtons(2);
    /// The middle button (the wheel pressed).
    pub const MIDDLE: PointerButtons = PointerButtons(4);
    /// The fourth ("back") button.
    pub const BACK: PointerButtons = PointerButtons(8);
    /// The fifth ("forward") button.
    pub const FORWARD: PointerButtons = PointerButtons(16);

    /// The set from the browser's bits (bits beyond the five buttons are dropped).
    pub const fn from_bits(bits: u8) -> PointerButtons {
        PointerButtons(bits & 0b1_1111)
    }

    /// The browser's bits of the set.
    pub const fn bits(self) -> u8 {
        self.0
    }

    /// True when no button is down.
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// True when `button` is down ([`PointerButton::Other`] is never in the set).
    pub const fn contains(self, button: PointerButton) -> bool {
        let bit = match button {
            PointerButton::Primary => 1,
            PointerButton::Secondary => 2,
            PointerButton::Middle => 4,
            PointerButton::Back => 8,
            PointerButton::Forward => 16,
            PointerButton::Other => 0,
        };
        self.0 & bit != 0
    }

    /// True when the primary button is down.
    pub const fn primary(self) -> bool {
        self.0 & 1 != 0
    }

    /// True when the secondary button is down.
    pub const fn secondary(self) -> bool {
        self.0 & 2 != 0
    }

    /// True when the middle button is down.
    pub const fn middle(self) -> bool {
        self.0 & 4 != 0
    }

    /// The union of two sets.
    pub const fn with(self, other: PointerButtons) -> PointerButtons {
        PointerButtons(self.0 | other.0)
    }
}

/// What kind of pointer an event comes from (the browser's `pointerType`). Not in C#.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PointerKind {
    /// A mouse or a trackpad (also any pointer type the browser does not name).
    #[default]
    Mouse,
    /// A pen or stylus.
    Pen,
    /// A finger on a touch screen.
    Touch,
}

/// The modifier keys held during an event. Not in C#.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ModifierKeys {
    /// Shift.
    pub shift: bool,
    /// Control (Ctrl).
    pub ctrl: bool,
    /// Alt (Option on a Mac).
    pub alt: bool,
    /// Meta: the Windows key, or Command on a Mac.
    pub meta: bool,
}

impl ModifierKeys {
    /// No modifier key held.
    pub const NONE: ModifierKeys = ModifierKeys { shift: false, ctrl: false, alt: false, meta: false };

    /// True when none of the four keys is held.
    pub const fn is_empty(self) -> bool {
        !(self.shift || self.ctrl || self.alt || self.meta)
    }
}

/// The button of a pointer event, from Dioxus's.
pub(crate) fn pointer_button(button: Option<MouseButton>) -> PointerButton {
    match button {
        Some(MouseButton::Primary) => PointerButton::Primary,
        Some(MouseButton::Secondary) => PointerButton::Secondary,
        Some(MouseButton::Auxiliary) => PointerButton::Middle,
        Some(MouseButton::Fourth) => PointerButton::Back,
        Some(MouseButton::Fifth) => PointerButton::Forward,
        Some(MouseButton::Unknown) | None => PointerButton::Other,
    }
}

/// The buttons down, from Dioxus's set.
pub(crate) fn pointer_buttons(set: MouseButtonSet) -> PointerButtons {
    let mut buttons = PointerButtons::NONE;
    for (button, bits) in [
        (MouseButton::Primary, PointerButtons::PRIMARY),
        (MouseButton::Secondary, PointerButtons::SECONDARY),
        (MouseButton::Auxiliary, PointerButtons::MIDDLE),
        (MouseButton::Fourth, PointerButtons::BACK),
        (MouseButton::Fifth, PointerButtons::FORWARD),
    ] {
        if set.contains(button) {
            buttons = buttons.with(bits);
        }
    }
    buttons
}

/// The kind of pointer, from the browser's `pointerType` ("mouse", "pen", "touch").
pub(crate) fn pointer_kind(pointer_type: &str) -> PointerKind {
    match pointer_type {
        "pen" => PointerKind::Pen,
        "touch" => PointerKind::Touch,
        _ => PointerKind::Mouse,
    }
}

/// The four modifier keys, from Dioxus's.
pub(crate) fn modifier_keys(modifiers: Modifiers) -> ModifierKeys {
    ModifierKeys { shift: modifiers.contains(Modifiers::SHIFT), ctrl: modifiers.contains(Modifiers::CONTROL), alt: modifiers.contains(Modifiers::ALT), meta: modifiers.contains(Modifiers::META) }
}

/// A wheel movement in CSS pixels, whatever unit the browser reported it in.
pub(crate) fn wheel_in_pixels(delta: WheelDelta) -> (f64, f64) {
    match delta {
        WheelDelta::Pixels(v) => (v.x, v.y),
        WheelDelta::Lines(v) => (v.x * PIXELS_PER_LINE, v.y * PIXELS_PER_LINE),
        WheelDelta::Pages(v) => (v.x * PIXELS_PER_PAGE, v.y * PIXELS_PER_PAGE),
    }
}

/// True for the keys whose default action (scrolling the page) the canvas suppresses while it
/// has the focus: the arrow keys and the space bar belong to the renderer there.
pub(crate) fn is_canvas_key(key: &str) -> bool {
    matches!(key, "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown" | " ")
}

/// Whether the canvas keeps a key press from the page (prevents the browser's default action):
/// one of the keys it always keeps ([`is_canvas_key`], by `key`) while neither Alt, Ctrl nor Meta
/// is held (those combinations keep the browser's meaning: Alt+Left is Back; Shift does not
/// count), or a key a layer claims (the layer's [`KeyClaims`] applies its own shortcut rule).
pub(crate) fn keeps_from_page(key: &str, modifiers: ModifierKeys, claimed: bool) -> bool {
    claimed || (is_canvas_key(key) && !(modifiers.alt || modifiers.ctrl || modifiers.meta))
}

/// The keys the browser keeps for itself while [`KeyClaims::keeps_browser_shortcuts`] is on, by
/// physical code: reload, fullscreen and the developer tools.
const BROWSER_KEYS: [&str; 3] = ["F5", "F11", "F12"];

/// A set of CLAIMED KEYS, by PHYSICAL code ("KeyW", "Tab", "PageDown", "Slash"): the key presses a
/// layer wants kept from the page, so that they do not scroll it, move the focus or open the
/// browser's find bar. Not in C#.
///
/// The canvas asks each layer about every key press through
/// [`CanvasRenderer::claims_key`](crate::CanvasRenderer::claims_key); a layer that keeps a
/// `KeyClaims` answers with [`KeyClaims::claims`]. It may change the set at any time (a menu that
/// claims Tab only while it is open): the next press is judged by the set as it is then.
///
/// BROWSER SHORTCUTS ARE KEPT by default: with Ctrl or Meta (Command) held, and for F5, F11 and
/// F12, no claim applies, so that copy, paste, reload, find, close and the developer tools keep
/// working whatever the layer claims. `set_keep_browser_shortcuts(false)` makes every claimed press
/// count (some shortcuts - closing a tab or the window - the browser never lets a page take).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyClaims {
    codes: std::collections::BTreeSet<String>,
    keep_browser_shortcuts: bool,
}

impl Default for KeyClaims {
    fn default() -> Self {
        KeyClaims::new()
    }
}

impl KeyClaims {
    /// No claimed key; browser shortcuts kept.
    pub fn new() -> KeyClaims {
        KeyClaims { codes: std::collections::BTreeSet::new(), keep_browser_shortcuts: true }
    }

    /// These physical codes claimed; browser shortcuts kept.
    pub fn of<I, S>(codes: I) -> KeyClaims
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let mut claims = KeyClaims::new();
        claims.set_codes(codes);
        claims
    }

    /// Claims one physical code (claiming it again changes nothing).
    pub fn claim(&mut self, code: impl Into<String>) {
        self.codes.insert(code.into());
    }

    /// Gives one code back; false when it was not claimed.
    pub fn release(&mut self, code: &str) -> bool {
        self.codes.remove(code)
    }

    /// Replaces the claimed codes with these.
    pub fn set_codes<I, S>(&mut self, codes: I)
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.codes = codes.into_iter().map(Into::into).collect();
    }

    /// Gives every code back.
    pub fn clear(&mut self) {
        self.codes.clear();
    }

    /// True when the code is claimed (whatever the modifiers).
    pub fn contains(&self, code: &str) -> bool {
        self.codes.contains(code)
    }

    /// The claimed codes, in sorted order.
    pub fn codes(&self) -> impl Iterator<Item = &str> {
        self.codes.iter().map(String::as_str)
    }

    /// The number of claimed codes.
    pub fn len(&self) -> usize {
        self.codes.len()
    }

    /// True when no code is claimed.
    pub fn is_empty(&self) -> bool {
        self.codes.is_empty()
    }

    /// Whether browser shortcuts are kept (see the type's documentation); true by default.
    pub fn keeps_browser_shortcuts(&self) -> bool {
        self.keep_browser_shortcuts
    }

    /// Keeps browser shortcuts (true, the default) or lets every claimed press count (false).
    pub fn set_keep_browser_shortcuts(&mut self, keep: bool) {
        self.keep_browser_shortcuts = keep;
    }

    /// Whether a press of `code` with these modifiers is claimed: the code is in the set and, while
    /// browser shortcuts are kept, neither Ctrl nor Meta is held and the code is not F5, F11 or
    /// F12. "Unidentified" (a key the browser does not name) is never claimed.
    pub fn claims(&self, code: &str, modifiers: ModifierKeys) -> bool {
        if code == "Unidentified" || !self.codes.contains(code) {
            return false;
        }
        !(self.keep_browser_shortcuts && (modifiers.ctrl || modifiers.meta || BROWSER_KEYS.contains(&code)))
    }
}

#[cfg(test)]
mod tests {
    use super::{is_canvas_key, keeps_from_page, modifier_keys, pointer_button, pointer_buttons, pointer_kind, wheel_in_pixels, KeyClaims, ModifierKeys, PointerButton, PointerButtons, PointerKind};
    use dioxus::html::geometry::WheelDelta;
    use dioxus::html::input_data::{decode_mouse_button_set, MouseButton};
    use dioxus::html::Modifiers;

    #[test]
    fn wheel_pixels_are_kept() {
        assert_eq!(wheel_in_pixels(WheelDelta::pixels(3.0, -120.0, 0.0)), (3.0, -120.0));
    }

    #[test]
    fn wheel_lines_and_pages_become_pixels() {
        assert_eq!(wheel_in_pixels(WheelDelta::lines(1.0, -3.0, 0.0)), (16.0, -48.0));
        assert_eq!(wheel_in_pixels(WheelDelta::pages(0.0, 1.0, 0.0)), (0.0, 400.0));
    }

    #[test]
    fn arrow_keys_and_space_belong_to_the_canvas() {
        for key in ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", " "] {
            assert!(is_canvas_key(key), "{key}");
        }
        for key in ["a", "Tab", "Enter", "+", "Escape"] {
            assert!(!is_canvas_key(key), "{key}");
        }
    }

    #[test]
    fn a_key_is_kept_from_the_page_when_the_canvas_keeps_it_or_a_layer_claims_it() {
        let none = ModifierKeys::NONE;
        assert!(keeps_from_page("ArrowUp", none, false), "the canvas's own keys, as before");
        assert!(keeps_from_page(" ", none, false));
        assert!(!keeps_from_page("Tab", none, false), "nothing changes while nobody claims");
        assert!(keeps_from_page("Tab", none, true));
    }

    #[test]
    fn the_canvas_keys_with_alt_ctrl_or_meta_keep_the_browser_meaning() {
        //Arrange
        let shift = ModifierKeys { shift: true, ..ModifierKeys::NONE };
        let alt = ModifierKeys { alt: true, ..ModifierKeys::NONE };
        let ctrl = ModifierKeys { ctrl: true, ..ModifierKeys::NONE };
        let meta = ModifierKeys { meta: true, ..ModifierKeys::NONE };
        //Act + Assert
        assert!(keeps_from_page("ArrowLeft", shift, false), "Shift with an arrow is still the canvas's");
        assert!(keeps_from_page(" ", shift, false));
        for (held, name) in [(alt, "Alt"), (ctrl, "Ctrl"), (meta, "Meta")] {
            for key in ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", " "] {
                assert!(!keeps_from_page(key, held, false), "{name}+{key:?} is the browser's (Alt+Left is Back)");
            }
        }
        assert!(keeps_from_page("ArrowLeft", alt, true), "a layer's claim still counts: its KeyClaims decides");
    }

    #[test]
    fn claimed_codes_are_judged_by_the_physical_code() {
        //Arrange
        let mut claims = KeyClaims::of(["KeyW", "Tab"]);
        //Act
        claims.claim("PageDown");
        claims.claim("Tab");
        let released = claims.release("KeyW");
        let released_again = claims.release("KeyW");
        //Assert
        assert!(released && !released_again);
        assert_eq!(claims.codes().collect::<Vec<_>>(), vec!["PageDown", "Tab"]);
        assert_eq!(claims.len(), 2);
        assert!(claims.claims("Tab", ModifierKeys::NONE) && claims.claims("PageDown", ModifierKeys::NONE));
        assert!(!claims.claims("KeyW", ModifierKeys::NONE), "given back");
        assert!(!claims.claims("tab", ModifierKeys::NONE), "codes are exact");
        assert!(claims.claims("Tab", ModifierKeys { shift: true, ..ModifierKeys::NONE }), "Shift+Tab is the claimed key too");
        assert!(claims.claims("Tab", ModifierKeys { alt: true, ..ModifierKeys::NONE }));
    }

    #[test]
    fn browser_shortcuts_stay_the_browsers_unless_switched_off() {
        //Arrange
        let mut claims = KeyClaims::of(["KeyS", "KeyF", "F5", "F11", "F12", "Unidentified"]);
        let ctrl = ModifierKeys { ctrl: true, ..ModifierKeys::NONE };
        let meta = ModifierKeys { meta: true, ..ModifierKeys::NONE };
        //Act + Assert: kept (the default)
        assert!(claims.keeps_browser_shortcuts());
        assert!(claims.claims("KeyS", ModifierKeys::NONE));
        assert!(!claims.claims("KeyS", ctrl), "Ctrl+S stays the browser's");
        assert!(!claims.claims("KeyF", meta), "Command+F stays the browser's");
        for code in ["F5", "F11", "F12"] {
            assert!(!claims.claims(code, ModifierKeys::NONE), "{code}");
        }
        assert!(!claims.claims("Unidentified", ModifierKeys::NONE), "a key the browser does not name");
        //Act + Assert: switched off
        claims.set_keep_browser_shortcuts(false);
        assert!(claims.claims("KeyS", ctrl) && claims.claims("F5", ModifierKeys::NONE));
        assert!(!claims.claims("Unidentified", ModifierKeys::NONE));
    }

    #[test]
    fn a_new_set_claims_nothing_and_can_be_replaced_or_cleared() {
        let mut claims = KeyClaims::default();
        assert!(claims.is_empty() && claims == KeyClaims::new());
        assert!(!claims.claims("Space", ModifierKeys::NONE));
        claims.set_codes(vec!["Space".to_string(), "Enter".to_string()]);
        assert!(claims.contains("Space") && claims.contains("Enter"));
        claims.set_codes(["Escape"]);
        assert!(!claims.contains("Space") && claims.contains("Escape"));
        claims.clear();
        assert!(claims.is_empty());
    }

    #[test]
    fn the_buttons_keep_the_browsers_bits() {
        //Arrange: the browser's `buttons` 1 + 2 + 4 + 16, as Dioxus decodes them
        let set = decode_mouse_button_set(0b1_0111);
        //Act
        let buttons = pointer_buttons(set);
        //Assert
        assert_eq!(buttons.bits(), 0b1_0111);
        assert!(buttons.primary() && buttons.secondary() && buttons.middle());
        assert!(buttons.contains(PointerButton::Forward) && !buttons.contains(PointerButton::Back));
        assert!(!buttons.contains(PointerButton::Other));
        assert!(pointer_buttons(decode_mouse_button_set(0)).is_empty());
        assert_eq!(PointerButtons::from_bits(0xFF).bits(), 0b1_1111, "bits beyond the five buttons are dropped");
    }

    #[test]
    fn the_button_that_changed_is_named_as_the_browser_numbers_it() {
        assert_eq!(pointer_button(Some(MouseButton::from_web_code(0))), PointerButton::Primary);
        assert_eq!(pointer_button(Some(MouseButton::from_web_code(1))), PointerButton::Middle);
        assert_eq!(pointer_button(Some(MouseButton::from_web_code(2))), PointerButton::Secondary);
        assert_eq!(pointer_button(Some(MouseButton::from_web_code(3))), PointerButton::Back);
        assert_eq!(pointer_button(Some(MouseButton::from_web_code(4))), PointerButton::Forward);
        assert_eq!(pointer_button(Some(MouseButton::from_web_code(-1))), PointerButton::Other, "a cancelled pointer");
        assert_eq!(pointer_button(None), PointerButton::Other);
    }

    #[test]
    fn the_pointer_kind_comes_from_the_pointer_type() {
        assert_eq!(pointer_kind("mouse"), PointerKind::Mouse);
        assert_eq!(pointer_kind("pen"), PointerKind::Pen);
        assert_eq!(pointer_kind("touch"), PointerKind::Touch);
        assert_eq!(pointer_kind(""), PointerKind::Mouse, "a type the browser does not name");
    }

    #[test]
    fn the_four_modifier_keys_are_read_and_the_others_ignored() {
        //Act
        let shift_meta = modifier_keys(Modifiers::SHIFT | Modifiers::META | Modifiers::CAPS_LOCK);
        let ctrl_alt = modifier_keys(Modifiers::CONTROL | Modifiers::ALT);
        //Assert
        assert_eq!(shift_meta, ModifierKeys { shift: true, ctrl: false, alt: false, meta: true });
        assert_eq!(ctrl_alt, ModifierKeys { shift: false, ctrl: true, alt: true, meta: false });
        assert!(modifier_keys(Modifiers::empty()).is_empty() && ModifierKeys::NONE.is_empty());
    }
}
