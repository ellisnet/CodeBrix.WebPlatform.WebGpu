//! The text that stands in a WebGPU area while the browser has not yet answered whether it has
//! WebGPU: [`GpuPending`], the words, and [`WebGpuPending`], the component that shows them - the pair
//! of the "not available" message ([`WebGpuUnavailable`](crate::WebGpuUnavailable)).
//!
//! WHAT IT IS FOR. In a browser this state lasts a few milliseconds. On a page that is prepared as
//! HTML when the application is built it is the state the page is prepared in, because the machine
//! that prepares it cannot know what a visitor's browser has: so the element is what a search engine
//! reads as the area's text, and it holds the area's space until the canvas arrives.

use dioxus::prelude::*;

/// The words shown while the browser's answer about WebGPU is not there yet. Show them with
/// [`WebGpuPending`], or with the application's own markup from [`GpuPending::TITLE`] and
/// [`GpuPending::TEXT`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GpuPending;

impl GpuPending {
    /// The heading to show.
    pub const TITLE: &'static str = "This part of the page is drawn with WebGPU";

    /// One plain sentence saying where the visitor sees it. It holds whatever the browser's answer
    /// will be.
    pub const TEXT: &'static str = "It appears in a browser with WebGPU switched on, such as a current Chrome or Edge, on a computer whose graphics the browser is allowed to use.";
}

/// Shows that a part of the page is drawn with WebGPU ([`GpuPending::TITLE`] as a heading) and where
/// it can be seen ([`GpuPending::TEXT`]), for the time in which the browser has not yet answered
/// whether it has WebGPU.
///
/// The component carries no styling of its own: give the box, the heading and the sentence the
/// application's classes with `class`, `heading_class` and `text_class` (the box's class is also the
/// place to give the area its size). The box has the id `webgpu-pending`. It has no ARIA role: it is
/// text of the page, not something to announce.
///
/// In a [`WebGpuBoundary`](crate::WebGpuBoundary) it goes into the property `pending`:
///
/// ```ignore
/// WebGpuBoundary {
///     pending: rsx! { WebGpuPending { class: "hero-area" } },
///     fallback: |reason| rsx! { WebGpuUnavailable { reason, class: "hero-area" } },
///     HeroAnimation {}
/// }
/// ```
///
/// It needs nothing of a boundary, so an application that asks about WebGPU itself - to decide which
/// piece of the application to load, for example - shows it for its own "not answered yet":
///
/// ```ignore
/// let has_webgpu = use_resource(has_webgpu_adapter); // codebrix_webplatform::browser
/// match has_webgpu() {
///     None => rsx! { WebGpuPending { class: "hero-area" } },
///     Some(true) => rsx! { HeroPiece {} },
///     Some(false) => rsx! { HeroStill {} },
/// }
/// ```
///
/// To say more about the area - what it shows, say - put an element of your own beside it; the
/// standard text stays as it is:
///
/// ```ignore
/// pending: rsx! {
///     p { "The pyramid turns slowly in the evening light." }
///     WebGpuPending {}
/// },
/// ```
#[component]
pub fn WebGpuPending(
    /// The classes of the box.
    #[props(default)]
    class: String,
    /// The classes of the heading.
    #[props(default)]
    heading_class: String,
    /// The classes of the sentence.
    #[props(default)]
    text_class: String,
) -> Element {
    rsx! {
        div {
            id: "webgpu-pending",
            class: if class.is_empty() { None } else { Some(class) },
            h2 { class: if heading_class.is_empty() { None } else { Some(heading_class) }, "{GpuPending::TITLE}" }
            p { class: if text_class.is_empty() { None } else { Some(text_class) }, "{GpuPending::TEXT}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use dioxus::prelude::*;

    use super::{GpuPending, WebGpuPending};
    use crate::test_page::TestPage;

    #[test]
    fn the_words_are_the_standard_ones() {
        assert_eq!(GpuPending::TITLE, "This part of the page is drawn with WebGPU");
        assert_eq!(
            GpuPending::TEXT,
            "It appears in a browser with WebGPU switched on, such as a current Chrome or Edge, on a computer whose graphics the browser is allowed to use."
        );
    }

    #[test]
    fn it_shows_the_words_on_its_own_without_a_boundary() {
        //Arrange
        fn page() -> Element {
            rsx! { WebGpuPending {} }
        }

        //Act
        let html = TestPage::new(page).html();

        //Assert
        assert_eq!(html, format!("<div id=\"webgpu-pending\"><h2>{}</h2><p>{}</p></div>", GpuPending::TITLE, GpuPending::TEXT));
    }

    #[test]
    fn it_takes_the_applications_classes_and_carries_no_inline_style() {
        //Arrange
        fn page() -> Element {
            rsx! { WebGpuPending { class: "area", heading_class: "area-title", text_class: "area-text" } }
        }

        //Act
        let html = TestPage::new(page).html();

        //Assert
        assert_eq!(
            html,
            format!("<div id=\"webgpu-pending\" class=\"area\"><h2 class=\"area-title\">{}</h2><p class=\"area-text\">{}</p></div>", GpuPending::TITLE, GpuPending::TEXT)
        );
        assert!(!html.contains("style"));
    }

    #[test]
    fn it_stands_for_an_applications_own_question_until_the_answer_is_there() {
        //Arrange
        #[component]
        fn Area(has_webgpu: Option<bool>) -> Element {
            match has_webgpu {
                None => rsx! { WebGpuPending {} },
                Some(true) => rsx! { canvas {} },
                Some(false) => rsx! { p { "a still" } },
            }
        }
        fn page() -> Element {
            rsx! { Area {} Area { has_webgpu: true } Area { has_webgpu: false } }
        }

        //Act
        let html = TestPage::new(page).html();

        //Assert
        assert!(html.starts_with("<div id=\"webgpu-pending\">"));
        assert!(html.ends_with("</div><canvas></canvas><p>a still</p>"));
    }
}
