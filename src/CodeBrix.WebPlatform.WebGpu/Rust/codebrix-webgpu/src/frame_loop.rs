//! The frame loop: the browser's animation frames (`requestAnimationFrame`, through web-sys),
//! with a wasm-bindgen `Closure` that schedules itself again after every frame. The browser
//! calls it once per display refresh while the page is visible and pauses it while it is hidden.
//!
//! NO FRAME BEFORE THE PAGE IS THE VISITOR'S. A page that arrives already drawn was drawn on a machine
//! that has no frames, and the application must draw the same page before it is attached to it. So a
//! loop delivers nothing outside a browser, and in one nothing until the application is attached.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use codebrix_webplatform_types::attach::attaching;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

/// A running frame loop. It calls its function once per animation frame, with the browser's
/// frame time in milliseconds, until it is stopped or dropped.
pub struct FrameLoop {
    state: Rc<LoopState>,
}

struct LoopState {
    callback: RefCell<Option<Closure<dyn FnMut(f64)>>>,
    request_id: Cell<Option<i32>>,
    running: Cell<bool>,
}

impl LoopState {
    fn request_next(&self) {
        // The callback first: without one this is no browser, where asking for the window panics.
        let callback = self.callback.borrow();
        let Some(callback) = callback.as_ref() else {
            return;
        };
        if let Some(window) = web_sys::window() {
            self.request_id.set(window.request_animation_frame(callback.as_ref().unchecked_ref()).ok());
        }
    }

    /// One animation frame: `on_frame` has it, unless the application is still being attached, and
    /// the next one is asked for.
    fn frame(&self, time: f64, on_frame: &mut impl FnMut(f64)) {
        self.request_id.set(None);
        if !self.running.get() {
            return;
        }
        if !attaching() {
            on_frame(time);
        }
        if self.running.get() {
            self.request_next();
        }
    }
}

impl FrameLoop {
    /// Starts a loop that calls `on_frame` once per animation frame. Never drop the loop from
    /// inside `on_frame`; stop it there instead ([`FrameLoop::stop`] is safe at any time).
    ///
    /// On a page that arrives already drawn the first frame comes once the application is attached to
    /// it. Outside a browser there are no frames: the loop can be started and stopped, and never calls
    /// `on_frame`.
    pub fn start(mut on_frame: impl FnMut(f64) + 'static) -> FrameLoop {
        let state = Rc::new(LoopState {
            callback: RefCell::new(None),
            request_id: Cell::new(None),
            running: Cell::new(true),
        });
        if !cfg!(target_arch = "wasm32") {
            return FrameLoop { state };
        }
        // The closure holds the loop only weakly, so dropping the FrameLoop frees everything.
        let weak = Rc::downgrade(&state);
        let callback = Closure::<dyn FnMut(f64)>::new(move |time: f64| {
            if let Some(state) = weak.upgrade() {
                state.frame(time, &mut on_frame);
            }
        });
        *state.callback.borrow_mut() = Some(callback);
        state.request_next();
        FrameLoop { state }
    }

    /// Stops the loop: no more frames are delivered.
    pub fn stop(&self) {
        self.state.running.set(false);
        let Some(id) = self.state.request_id.take() else {
            return;
        };
        if let Some(window) = web_sys::window() {
            let _ = window.cancel_animation_frame(id);
        }
    }
}

impl Drop for FrameLoop {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use super::{FrameLoop, LoopState};
    use crate::test_page::Attaching;

    fn running() -> LoopState {
        LoopState { callback: RefCell::new(None), request_id: Cell::new(None), running: Cell::new(true) }
    }

    #[test]
    fn outside_a_browser_a_loop_starts_and_stops_and_has_no_frames() {
        //Arrange
        let frames = Rc::new(Cell::new(0));
        let counted = frames.clone();

        //Act
        let frame_loop = FrameLoop::start(move |_| counted.set(counted.get() + 1));
        frame_loop.stop();
        drop(frame_loop);

        //Assert
        assert_eq!(frames.get(), 0);
    }

    #[test]
    fn frames_are_delivered_once_the_application_is_attached() {
        //Arrange
        let state = running();
        let mut frames = Vec::new();
        let attaching = Attaching::begin();

        //Act
        state.frame(16.0, &mut |time| frames.push(time));
        drop(attaching);
        state.frame(32.0, &mut |time| frames.push(time));

        //Assert
        assert_eq!(frames, [32.0]);
    }

    #[test]
    fn a_stopped_loop_delivers_nothing() {
        //Arrange
        let state = running();
        let mut frames = 0;

        //Act
        state.frame(16.0, &mut |_| state.running.set(false));
        state.frame(32.0, &mut |_| frames += 1);

        //Assert
        assert_eq!(frames, 0);
    }
}
