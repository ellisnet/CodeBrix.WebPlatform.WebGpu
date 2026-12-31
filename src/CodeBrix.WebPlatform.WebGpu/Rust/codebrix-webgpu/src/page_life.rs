//! What becomes of the page's WebGPU device while the browser keeps the page for its Back button:
//! [`HiddenPage`], the choice a [`WebGpuBoundary`](crate::WebGpuBoundary) makes, and the page-wide
//! state behind it.
//!
//! THE PROBLEM. A visitor who follows a link to another PAGE (a full page load) leaves this one, but
//! the browser does not take it down: it keeps the last few pages whole, so that Back shows them at
//! once - each with its device and everything the device holds on the graphics card. A few pages
//! with a scene each fill a small card.
//!
//! THE CURE is to destroy the device when the page is hidden for good (the browser's `pagehide`) and,
//! if the page is shown again from the browser's keeping (`pageshow` with `persisted`), to ask for a
//! new device and make what is inside the boundaries anew. The page has ONE device, shared by every
//! boundary, so the choice is the page's: when any boundary asks for the release, the device goes
//! and EVERY boundary's content is made anew.

use std::cell::RefCell;

use dioxus::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

use crate::boundary::destroy_page_gpu;

/// What a [`WebGpuBoundary`](crate::WebGpuBoundary) wants done with the page's WebGPU device when the
/// visitor leaves the page by a full page load and the browser keeps the page for its Back button.
/// The page has one device: of the wishes of the boundaries on it, the one that comes LAST in this
/// list wins.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum HiddenPage {
    /// The device stays, with everything it holds on the graphics card, for as long as the browser
    /// keeps the page (the default). Back shows the page as it was, still running.
    #[default]
    KeepDevice,
    /// The device is destroyed when the page is hidden, and its memory is free at once. On a page
    /// that comes back, a new device is asked for and the content of every boundary is MADE ANEW, as
    /// on its first appearance: its components start from their first state. What the page keeps
    /// outside the boundaries (signals, a route, the scroll position, fetched bytes) is as it was.
    ReleaseDevice,
    /// The device is destroyed when the page is hidden, and a page that comes back is LOADED AGAIN.
    /// For a page whose content cannot be made anew by itself, because it keeps something of the old
    /// device outside the boundaries.
    ReleaseDeviceAndReload,
}

/// What a page that is shown has to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OnShow {
    /// Nothing: it is new, or it still has its device.
    Nothing,
    /// The content of every boundary is made anew.
    MakeAnew,
    /// The page is loaded again.
    Reload,
}

/// The boundaries of the page and what they want (browser-free, so that it is tested on the host).
struct PageLife<T> {
    next_id: u64,
    /// Each boundary there is: its number, its wish, and how to tell it to make its content anew.
    boundaries: Vec<(u64, HiddenPage, T)>,
    /// What the page does: the strongest wish of its boundaries - and, while it has none, what it did
    /// last, because the device outlives the boundaries (the next one takes it over).
    page: HiddenPage,
    /// True from the release of the device until the page is shown again.
    released: bool,
}

impl<T> Default for PageLife<T> {
    fn default() -> PageLife<T> {
        PageLife { next_id: 0, boundaries: Vec::new(), page: HiddenPage::KeepDevice, released: false }
    }
}

impl<T> PageLife<T> {
    fn join(&mut self, boundary: T) -> u64 {
        self.next_id += 1;
        self.boundaries.push((self.next_id, HiddenPage::KeepDevice, boundary));
        self.next_id
    }

    fn wish(&mut self, id: u64, wish: HiddenPage) {
        if let Some(entry) = self.boundaries.iter_mut().find(|(known, _, _)| *known == id) {
            entry.1 = wish;
        }
        self.page = self.boundaries.iter().map(|(_, wish, _)| *wish).max().unwrap_or(self.page);
    }

    fn leave(&mut self, id: u64) {
        self.boundaries.retain(|(known, _, _)| *known != id);
        self.page = self.boundaries.iter().map(|(_, wish, _)| *wish).max().unwrap_or(self.page);
    }

    /// The page is hidden: true when its device is to be destroyed now.
    fn hide(&mut self) -> bool {
        self.released = self.page != HiddenPage::KeepDevice;
        self.released
    }

    /// The page is shown (`kept`: from the browser's keeping).
    fn show(&mut self, kept: bool) -> OnShow {
        let released = std::mem::take(&mut self.released);
        match (released && kept, self.page) {
            (false, _) | (true, HiddenPage::KeepDevice) => OnShow::Nothing,
            (true, HiddenPage::ReleaseDevice) => OnShow::MakeAnew,
            (true, HiddenPage::ReleaseDeviceAndReload) => OnShow::Reload,
        }
    }
}

thread_local! {
    static PAGE: RefCell<PageLife<Signal<u64>>> = RefCell::new(PageLife::default());
    /// The window's listeners, once a boundary has asked for more than keeping the device.
    static LISTENERS: RefCell<Option<Listeners>> = const { RefCell::new(None) };
}

/// The two listeners on the window, kept for the life of the page.
struct Listeners {
    _hidden: Closure<dyn FnMut(web_sys::PageTransitionEvent)>,
    _shown: Closure<dyn FnMut(web_sys::PageTransitionEvent)>,
}

/// A boundary appears; `made_anew` is raised by one when it is to make its content anew. Returns its
/// number.
pub(crate) fn join(made_anew: Signal<u64>) -> u64 {
    PAGE.with(|page| page.borrow_mut().join(made_anew))
}

/// What the boundary wants done with the device (told at every render of it). The window is listened
/// to from the first wish that needs it: a page that keeps its device has no listener.
pub(crate) fn wish(id: u64, wish: HiddenPage) {
    PAGE.with(|page| page.borrow_mut().wish(id, wish));
    if wish != HiddenPage::KeepDevice {
        LISTENERS.with(|listeners| {
            let mut listeners = listeners.borrow_mut();
            if listeners.is_none() {
                *listeners = listen();
            }
        });
    }
}

/// A boundary has gone.
pub(crate) fn leave(id: u64) {
    let _ = PAGE.try_with(|page| page.borrow_mut().leave(id));
}

/// Listens for the page being hidden and shown. Outside a browser there is no window to listen to (and
/// asking for it would panic).
fn listen() -> Option<Listeners> {
    if !cfg!(target_arch = "wasm32") {
        return None;
    }
    let window = web_sys::window()?;
    let hidden = Closure::<dyn FnMut(web_sys::PageTransitionEvent)>::new(|_| page_hidden());
    let shown = Closure::<dyn FnMut(web_sys::PageTransitionEvent)>::new(|event: web_sys::PageTransitionEvent| page_shown(event.persisted()));
    window.add_event_listener_with_callback("pagehide", hidden.as_ref().unchecked_ref()).ok()?;
    window.add_event_listener_with_callback("pageshow", shown.as_ref().unchecked_ref()).ok()?;
    Some(Listeners { _hidden: hidden, _shown: shown })
}

/// The page is hidden for good, or kept by the browser for its Back button.
fn page_hidden() {
    if PAGE.with(|page| page.borrow_mut().hide()) {
        destroy_page_gpu();
    }
}

/// The page is shown: new, or (`kept`) from the browser's keeping.
fn page_shown(kept: bool) {
    match PAGE.with(|page| page.borrow_mut().show(kept)) {
        OnShow::Nothing => {}
        OnShow::MakeAnew => {
            // Taken out first: a boundary may appear or go while the others are told.
            let boundaries: Vec<Signal<u64>> = PAGE.with(|page| page.borrow().boundaries.iter().map(|(_, _, boundary)| *boundary).collect());
            for mut boundary in boundaries {
                boundary += 1;
            }
        }
        OnShow::Reload => {
            if let Some(window) = web_sys::window() {
                let _ = window.location().reload();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{HiddenPage, OnShow, PageLife};

    #[test]
    fn a_page_keeps_its_device_unless_a_boundary_asks_for_its_release() {
        //Arrange
        let mut page = PageLife::<()>::default();
        let id = page.join(());

        //Act
        page.wish(id, HiddenPage::default());

        //Assert
        assert!(!page.hide(), "as before the option existed");
        assert_eq!(page.show(true), OnShow::Nothing);
    }

    #[test]
    fn a_released_page_that_comes_back_makes_its_content_anew_once() {
        //Arrange
        let mut page = PageLife::<()>::default();
        let id = page.join(());
        page.wish(id, HiddenPage::ReleaseDevice);

        //Act
        let released = page.hide();
        let back = page.show(true);
        let shown_again = page.show(true);

        //Assert
        assert!(released);
        assert_eq!(back, OnShow::MakeAnew);
        assert_eq!(shown_again, OnShow::Nothing);
    }

    #[test]
    fn a_new_page_is_not_made_anew() {
        //Arrange
        let mut page = PageLife::<()>::default();
        let id = page.join(());
        page.wish(id, HiddenPage::ReleaseDevice);

        //Act
        let shown = page.show(false);

        //Assert
        assert_eq!(shown, OnShow::Nothing);
    }

    #[test]
    fn a_page_may_be_loaded_again_instead() {
        //Arrange
        let mut page = PageLife::<()>::default();
        let id = page.join(());
        page.wish(id, HiddenPage::ReleaseDeviceAndReload);

        //Act
        let released = page.hide();

        //Assert
        assert!(released);
        assert_eq!(page.show(true), OnShow::Reload);
    }

    #[test]
    fn the_strongest_wish_of_the_boundaries_is_the_pages() {
        //Arrange
        let mut page = PageLife::<()>::default();
        let (first, second, third) = (page.join(()), page.join(()), page.join(()));

        //Act
        page.wish(first, HiddenPage::ReleaseDevice);
        page.wish(second, HiddenPage::KeepDevice);
        let of_two = page.page;
        page.wish(third, HiddenPage::ReleaseDeviceAndReload);
        let of_three = page.page;
        page.leave(third);

        //Assert
        assert_eq!(of_two, HiddenPage::ReleaseDevice);
        assert_eq!(of_three, HiddenPage::ReleaseDeviceAndReload);
        assert_eq!(page.page, HiddenPage::ReleaseDevice);
    }

    #[test]
    fn the_wish_outlives_the_last_boundary_as_the_device_does() {
        //Arrange
        let mut page = PageLife::<()>::default();
        let id = page.join(());
        page.wish(id, HiddenPage::ReleaseDevice);

        //Act
        page.leave(id);

        //Assert
        assert!(page.hide(), "the page's device is still there for the next boundary");
    }

    #[test]
    fn a_boundary_that_changes_its_mind_is_heard() {
        //Arrange
        let mut page = PageLife::<()>::default();
        let id = page.join(());
        page.wish(id, HiddenPage::ReleaseDevice);

        //Act
        page.wish(id, HiddenPage::KeepDevice);

        //Assert
        assert!(!page.hide());
    }
}
