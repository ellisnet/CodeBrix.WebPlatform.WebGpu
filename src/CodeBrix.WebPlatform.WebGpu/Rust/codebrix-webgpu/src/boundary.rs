//! [`WebGpuBoundary`]: a part of the page that exists only where WebGPU works, with an optional
//! fallback in its place where it does not, and an optional element in its place while the browser
//! has not answered yet; and [`use_gpu`], which hands the boundary's context to the components inside
//! it.
//!
//! THE ONE REQUEST OF THE PAGE: every boundary of the page shares one answer. The first boundary
//! to appear asks the browser ([`GpuContext::request`]); boundaries that appear while it waits wait
//! for the same answer, and boundaries that appear later take it at once. So a page with several
//! boundaries asks the browser once and draws on one device. Two cases ask again: the asking
//! boundary goes away before the browser has answered (the next boundary that waits asks in its
//! place), and the device of the answer has been lost (the next boundary to appear asks for a new
//! one).
//!
//! HOW IT ASKS: by default exactly as [`GpuContext::request`] does. A page that needs more of the
//! device - a power preference, features (required, or optional: asked for only where the adapter
//! has them), limits - says so ONCE, before its first boundary appears, with
//! [`set_page_gpu_options`] ([`PageGpuOptions`]).
//!
//! A PAGE THAT ARRIVES ALREADY DRAWN (its HTML was made when the application was built) was drawn in
//! the state "no answer yet", and the browser is asked only once the application is attached to it
//! (asking.rs), so that both draw the same page. OUTSIDE A BROWSER there is nobody to ask, and the
//! page's request is never answered: not on the machine that makes the HTML, and not in any other
//! program, whatever graphics the machine has.
//!
//! WHEN THE PAGE IS LEFT for another page and the browser keeps it for its Back button, the device
//! stays with it unless a boundary says otherwise ([`HiddenPage`], page_life.rs).

use std::cell::RefCell;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use dioxus::prelude::*;

use crate::asking::may_ask;
use crate::context::{GpuContext, GpuUnavailable};
use crate::page_life::{self, HiddenPage};

/// A part of the page that is made only where WebGPU works. Where it does not, the boundary shows
/// its `fallback` instead (given the reason), or nothing when it has none, and the part is never
/// made: its components do not run, so they load nothing and show no message.
///
/// The components inside read the context with [`use_gpu`]. While the browser is still answering
/// (usually a few milliseconds; on a page that arrives already drawn, from the page's arrival until
/// the application is attached to it and has its answer) the boundary shows its `pending` element, or nothing when it has
/// none; give the space around it a fixed size if the page must not move when the part appears.
///
/// `pending` is for a page that is prepared as HTML when the application is built: the machine that
/// prepares it cannot know what the visitor's browser has, so the page is prepared in the state "no
/// answer yet", and the `pending` element is what a search engine reads in this place.
/// [`WebGpuPending`](crate::WebGpuPending) is the standard text for it. A visitor whose browser has
/// WebGPU can see it for a moment before the part appears; the application's own classes hide it
/// where that is not wanted.
///
/// Every boundary of the page shares ONE request to the browser and one device (see the module's
/// documentation). The request asks as [`GpuContext::request`] does, unless the page said otherwise
/// with [`set_page_gpu_options`] before its first boundary appeared.
///
/// A PAGE THE BROWSER KEEPS (Not in C#). A visitor who follows a link that loads another page leaves
/// this one whole in the browser's keeping, for its Back button - with the device and all it holds on
/// the graphics card, one such page after the other. `when_page_hides: HiddenPage::ReleaseDevice` lets
/// the device go when the page is hidden, and makes the boundary's content anew, on a new device, if
/// the page is shown again. The default keeps the device. See [`HiddenPage`].
///
/// ```ignore
/// // Nothing at all where WebGPU is not available:
/// WebGpuBoundary { HeroAnimation {} }
///
/// // A picture in its place:
/// WebGpuBoundary {
///     fallback: |_| rsx! { img { src: "/hero-still.webp" } },
///     HeroAnimation {}
/// }
///
/// // The standard text while the browser has not answered, the standard message where it says no:
/// WebGpuBoundary {
///     pending: rsx! { WebGpuPending { class: "hero-area" } },
///     fallback: |reason| rsx! { WebGpuUnavailable { reason, class: "hero-area" } },
///     HeroAnimation {}
/// }
///
/// // The graphics memory is let go when the visitor follows a link to another page:
/// WebGpuBoundary { when_page_hides: HiddenPage::ReleaseDevice, HeroAnimation {} }
/// ```
#[component]
pub fn WebGpuBoundary(
    /// What to show where WebGPU is not available, given the reason. Leave it out to show nothing.
    fallback: Option<Callback<GpuUnavailable, Element>>,
    /// What to show while the browser has not answered whether it has WebGPU: the standard text
    /// ([`WebGpuPending`](crate::WebGpuPending)) or any element. It gives way to the children, or to
    /// the fallback. Leave it out to show nothing.
    pending: Option<Element>,
    /// What becomes of the page's device when the visitor leaves the page by a full page load and the
    /// browser keeps the page for its Back button (Not in C#). The default keeps it; the page has one
    /// device, so the strongest wish of its boundaries is the page's ([`HiddenPage`]).
    #[props(default)]
    when_page_hides: HiddenPage,
    /// The part of the page that draws with WebGPU. It is made only once WebGPU is available.
    children: Element,
) -> Element {
    // Raised when the content is to be made anew, on a new device.
    let made_anew = use_signal(|| 0u64);
    let id = use_hook(|| page_life::join(made_anew));
    use_drop(move || page_life::leave(id));
    page_life::wish(id, when_page_hides);
    let answer = use_resource(move || {
        let made = made_anew();
        async move { (made, page_gpu().await) }
    });
    let state = answer.read();
    let made = made_anew();
    // An answer for the content that was there before counts as none: the old content goes at once,
    // the new one is made with the new answer.
    let answer = state.as_ref().filter(|(for_content, _)| *for_content == made).map(|(_, answer)| answer);
    area(answer, pending, fallback, |context| rsx! { GpuProvider { key: "{made}", context: context.clone(), {children} } })
}

/// What stands in the boundary's place: with an answer, what `drawn` makes with the context, or the
/// fallback; without one, the `pending` element. What was left out is an empty place.
fn area<T>(answer: Option<&Result<T, GpuUnavailable>>, pending: Option<Element>, fallback: Option<Callback<GpuUnavailable, Element>>, drawn: impl FnOnce(&T) -> Element) -> Element {
    match answer {
        Some(Ok(context)) => drawn(context),
        Some(Err(reason)) => match fallback {
            Some(fallback) => fallback.call(reason.clone()),
            None => rsx! {},
        },
        None => pending.unwrap_or_else(|| rsx! {}),
    }
}

/// The context of the [`WebGpuBoundary`] this component is inside: the page's one WebGPU context.
/// Clone it freely; every clone is the same device.
///
/// # Panics
/// When the component is not inside a [`WebGpuBoundary`] (nor below a context the application
/// provided itself with `use_context_provider`).
pub fn use_gpu() -> GpuContext {
    match try_use_context::<GpuContext>() {
        Some(context) => context,
        None => panic!("use_gpu() was called in a component that is not inside a WebGpuBoundary: put the component inside one."),
    }
}

/// Provides the context to the boundary's children.
#[component]
fn GpuProvider(context: GpuContext, children: Element) -> Element {
    use_context_provider(|| context);
    children
}

/// How the page's ONE request for WebGPU (the one every [`WebGpuBoundary`] shares) asks for the
/// adapter and the device. The default asks exactly as [`GpuContext::request`] does: no power
/// preference, no features, WebGPU's default limits.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PageGpuOptions {
    /// Which adapter the browser should prefer (the default: no preference).
    pub power_preference: wgpu::PowerPreference,
    /// Features the device MUST have. An adapter without one of them gives
    /// [`GpuUnavailable::NoDevice`] (so the boundaries show their fallbacks).
    pub required_features: wgpu::Features,
    /// Features asked for only WHERE THE ADAPTER HAS THEM: a browser without one still gives a
    /// device, without that feature. Read `use_gpu().device().features()` to see which it got.
    pub optional_features: wgpu::Features,
    /// The device's limits; `None` asks for WebGPU's default limits. Limits the adapter cannot give
    /// make [`GpuUnavailable::NoDevice`].
    pub required_limits: Option<wgpu::Limits>,
}

impl PageGpuOptions {
    /// The features the device is asked for, given the adapter's: every required feature, and the
    /// optional ones the adapter has.
    pub fn features_for(&self, adapter_features: wgpu::Features) -> wgpu::Features {
        self.required_features | (self.optional_features & adapter_features)
    }
}

/// Says how the page's one request for WebGPU asks (see [`PageGpuOptions`]). Call it ONCE, before
/// the page's first [`WebGpuBoundary`] appears - at the top of the application's root component:
///
/// ```ignore
/// #[component]
/// fn App() -> Element {
///     use_hook(|| set_page_gpu_options(PageGpuOptions { optional_features: wgpu::Features::TIMESTAMP_QUERY, ..PageGpuOptions::default() }));
///     rsx! { WebGpuBoundary { fallback: |_| rsx! { p { "..." } }, Scenes {} } }
/// }
/// ```
///
/// Options set after the page has asked do not change the answer it has: they are used only if the
/// page has to ask again (after its device was lost).
pub fn set_page_gpu_options(options: PageGpuOptions) {
    PAGE_GPU_OPTIONS.with(|current| *current.borrow_mut() = options);
}

thread_local! {
    /// The page's one answer to "may this page use WebGPU?".
    static PAGE_GPU: SharedAnswer<Result<GpuContext, GpuUnavailable>> = SharedAnswer::new();
    /// How the page asks.
    static PAGE_GPU_OPTIONS: RefCell<PageGpuOptions> = RefCell::new(PageGpuOptions::default());
}

/// Destroys the device of the page's one answer, if it has one; the next boundary that needs a device
/// asks for a new one.
pub(crate) fn destroy_page_gpu() {
    if let Some(Ok(context)) = PAGE_GPU.with(SharedAnswer::answered) {
        context.destroy();
    }
}

/// The page's WebGPU context: asked for once (with the page's options), shared by every boundary.
async fn page_gpu() -> Result<GpuContext, GpuUnavailable> {
    let shared = PAGE_GPU.with(SharedAnswer::clone);
    let options = PAGE_GPU_OPTIONS.with(|current| current.borrow().clone());
    shared.get(move || request_page(options), |answer| matches!(answer, Ok(context) if context.is_lost())).await
}

/// Asks the browser for an adapter and a device with the page's options, once the application is
/// attached to its page. Outside a browser it is never answered, also in a program built with a native
/// backend of `wgpu`: with a context the boundary would make its children, and a canvas needs a
/// browser.
async fn request_page(options: PageGpuOptions) -> Result<GpuContext, GpuUnavailable> {
    may_ask(cfg!(target_arch = "wasm32")).await;
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter_options = wgpu::RequestAdapterOptions { power_preference: options.power_preference, ..wgpu::RequestAdapterOptions::default() };
    let adapter = instance.request_adapter(&adapter_options).await.map_err(|_| GpuUnavailable::NoAdapter)?;
    let descriptor = wgpu::DeviceDescriptor {
        label: Some("codebrix-webgpu device"),
        required_features: options.features_for(adapter.features()),
        required_limits: options.required_limits.clone().unwrap_or_default(),
        ..wgpu::DeviceDescriptor::default()
    };
    let (device, queue) = adapter.request_device(&descriptor).await.map_err(|error| GpuUnavailable::NoDevice(error.to_string()))?;
    Ok(GpuContext::from_parts(instance, adapter, device, queue))
}

/// One answer that any number of callers wait for, asked for by the first of them only.
struct SharedAnswer<T> {
    state: Rc<RefCell<State<T>>>,
}

impl<T> Clone for SharedAnswer<T> {
    fn clone(&self) -> Self {
        SharedAnswer { state: self.state.clone() }
    }
}

enum State<T> {
    /// Nobody has asked yet (or the asker went away before the answer came).
    NotAsked,
    /// One caller is asking; the others wait (their wakers).
    Asking(Vec<Waker>),
    /// The answer, for everybody.
    Answered(T),
}

impl<T: Clone> SharedAnswer<T> {
    fn new() -> Self {
        SharedAnswer { state: Rc::new(RefCell::new(State::NotAsked)) }
    }

    /// The answer: asked for with `ask` when nobody has asked yet (or the answer is `stale`),
    /// otherwise the answer another caller is waiting for or has already had.
    async fn get<F, Fut>(&self, ask: F, stale: impl Fn(&T) -> bool) -> T
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = T>,
    {
        let mut ask = Some(ask);
        loop {
            // The state is borrowed only inside this block, never across an await.
            let asking = {
                let mut state = self.state.borrow_mut();
                let asking = match &*state {
                    State::Answered(answer) if !stale(answer) => return answer.clone(),
                    State::Asking(_) => false,
                    _ => true,
                };
                if asking {
                    *state = State::Asking(Vec::new());
                }
                asking
            };
            if asking {
                // A caller asks once at most: it returns with the answer it asked for.
                let ask = ask.take().expect("a caller asks once at most");
                let mut guard = AskGuard { shared: self, answered: false };
                let answer = ask().await;
                guard.answer(answer.clone());
                return answer;
            }
            Changed { shared: self, waiting: false }.await;
        }
    }

    /// The answer, if there is one already.
    fn answered(&self) -> Option<T> {
        match &*self.state.borrow() {
            State::Answered(answer) => Some(answer.clone()),
            _ => None,
        }
    }

    /// Sets the state and wakes every waiting caller.
    fn settle(&self, new_state: State<T>) {
        let old = std::mem::replace(&mut *self.state.borrow_mut(), new_state);
        if let State::Asking(wakers) = old {
            for waker in wakers {
                waker.wake();
            }
        }
    }
}

/// The asking caller's promise to settle the state: with the answer, or - when the caller goes
/// away before it has one - back to "not asked", so that a waiting caller asks in its place.
struct AskGuard<'a, T: Clone> {
    shared: &'a SharedAnswer<T>,
    answered: bool,
}

impl<T: Clone> AskGuard<'_, T> {
    fn answer(&mut self, answer: T) {
        self.answered = true;
        self.shared.settle(State::Answered(answer));
    }
}

impl<T: Clone> Drop for AskGuard<'_, T> {
    fn drop(&mut self) {
        if !self.answered {
            self.shared.settle(State::NotAsked);
        }
    }
}

/// Waits until the state may have changed (the asking caller settled it).
struct Changed<'a, T> {
    shared: &'a SharedAnswer<T>,
    waiting: bool,
}

impl<T> Future for Changed<'_, T> {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.waiting {
            return Poll::Ready(());
        }
        let shared = self.shared;
        match &mut *shared.state.borrow_mut() {
            State::Asking(wakers) => wakers.push(cx.waker().clone()),
            _ => return Poll::Ready(()),
        }
        self.waiting = true;
        Poll::Pending
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::future::Future;
    use std::pin::{pin, Pin};
    use std::rc::Rc;
    use std::task::{Context, Poll, Waker};

    use dioxus::prelude::*;

    use super::{area, request_page, set_page_gpu_options, PageGpuOptions, SharedAnswer, State, WebGpuBoundary, PAGE_GPU, PAGE_GPU_OPTIONS};
    use crate::context::GpuUnavailable;
    use crate::page_life::HiddenPage;
    use crate::pending::WebGpuPending;
    use crate::test_page::{Attaching, Poller, TestPage};
    use crate::unavailable::WebGpuUnavailable;

    /// Polls a future once.
    fn poll_once<F: Future>(future: Pin<&mut F>) -> Poll<F::Output> {
        future.poll(&mut Context::from_waker(Waker::noop()))
    }

    /// A future that waits until its gate is opened.
    struct Gate(Rc<Cell<bool>>);

    impl Future for Gate {
        type Output = ();

        fn poll(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<()> {
            if self.0.get() {
                Poll::Ready(())
            } else {
                Poll::Pending
            }
        }
    }

    /// An ask that counts its calls, waits for the gate, then answers `value`.
    fn ask(count: &Rc<Cell<u32>>, gate: &Rc<Cell<bool>>, value: u32) -> impl FnOnce() -> Pin<Box<dyn Future<Output = u32>>> {
        let count = count.clone();
        let gate = gate.clone();
        move || {
            Box::pin(async move {
                count.set(count.get() + 1);
                Gate(gate).await;
                value
            })
        }
    }

    #[test]
    fn callers_that_wait_together_share_one_request() {
        //Arrange
        let shared = SharedAnswer::<u32>::new();
        let count = Rc::new(Cell::new(0));
        let gate = Rc::new(Cell::new(false));
        let mut first = pin!(shared.get(ask(&count, &gate, 7), |_| false));
        let mut second = pin!(shared.get(ask(&count, &gate, 9), |_| false));

        //Act
        let first_before = poll_once(first.as_mut());
        let second_before = poll_once(second.as_mut());
        gate.set(true);
        let first_after = poll_once(first.as_mut());
        let second_after = poll_once(second.as_mut());

        //Assert
        assert_eq!(first_before, Poll::Pending);
        assert_eq!(second_before, Poll::Pending);
        assert_eq!(first_after, Poll::Ready(7));
        assert_eq!(second_after, Poll::Ready(7));
        assert_eq!(count.get(), 1);
    }

    #[test]
    fn a_later_caller_takes_the_answer_without_asking() {
        //Arrange
        let shared = SharedAnswer::<u32>::new();
        let count = Rc::new(Cell::new(0));
        let gate = Rc::new(Cell::new(true));
        let first = pin!(shared.get(ask(&count, &gate, 7), |_| false));
        assert_eq!(poll_once(first), Poll::Ready(7));

        //Act
        let later = poll_once(pin!(shared.get(ask(&count, &gate, 9), |_| false)));

        //Assert
        assert_eq!(later, Poll::Ready(7));
        assert_eq!(count.get(), 1);
    }

    #[test]
    fn there_is_an_answer_only_once_the_asker_has_it() {
        //Arrange
        let shared = SharedAnswer::<u32>::new();
        let count = Rc::new(Cell::new(0));
        let gate = Rc::new(Cell::new(false));
        let mut first = pin!(shared.get(ask(&count, &gate, 7), |_| false));

        //Act
        let not_asked = shared.answered();
        let _ = poll_once(first.as_mut());
        let asking = shared.answered();
        gate.set(true);
        let _ = poll_once(first.as_mut());

        //Assert
        assert_eq!((not_asked, asking), (None, None));
        assert_eq!(shared.answered(), Some(7));
    }

    #[test]
    fn a_waiting_caller_asks_when_the_asker_goes_away() {
        //Arrange
        let shared = SharedAnswer::<u32>::new();
        let count = Rc::new(Cell::new(0));
        let closed = Rc::new(Cell::new(false));
        let open = Rc::new(Cell::new(true));
        let mut first = Box::pin(shared.get(ask(&count, &closed, 7), |_| false));
        let mut second = pin!(shared.get(ask(&count, &open, 9), |_| false));
        assert_eq!(poll_once(first.as_mut()), Poll::Pending);
        assert_eq!(poll_once(second.as_mut()), Poll::Pending);

        //Act
        drop(first);
        let second_after = poll_once(second.as_mut());

        //Assert
        assert_eq!(second_after, Poll::Ready(9));
        assert_eq!(count.get(), 2);
    }

    #[test]
    fn a_stale_answer_is_asked_for_again() {
        //Arrange
        let shared = SharedAnswer::<u32>::new();
        let count = Rc::new(Cell::new(0));
        let gate = Rc::new(Cell::new(true));
        assert_eq!(poll_once(pin!(shared.get(ask(&count, &gate, 7), |_| false))), Poll::Ready(7));

        //Act
        let again = poll_once(pin!(shared.get(ask(&count, &gate, 9), |answer| *answer == 7)));

        //Assert
        assert_eq!(again, Poll::Ready(9));
        assert_eq!(count.get(), 2);
    }

    #[test]
    fn the_default_options_ask_as_request_does() {
        //Arrange
        let options = PageGpuOptions::default();

        //Act
        let features = options.features_for(wgpu::Features::all());

        //Assert
        assert_eq!(options.power_preference, wgpu::PowerPreference::None);
        assert_eq!(features, wgpu::Features::empty());
        assert_eq!(options.required_limits, None);
    }

    #[test]
    fn optional_features_are_asked_for_only_where_the_adapter_has_them() {
        //Arrange
        let options = PageGpuOptions { required_features: wgpu::Features::DEPTH_CLIP_CONTROL, optional_features: wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::SHADER_F16, ..PageGpuOptions::default() };

        //Act
        let with = options.features_for(wgpu::Features::TIMESTAMP_QUERY);
        let without = options.features_for(wgpu::Features::empty());

        //Assert
        assert_eq!(with, wgpu::Features::DEPTH_CLIP_CONTROL | wgpu::Features::TIMESTAMP_QUERY);
        assert_eq!(without, wgpu::Features::DEPTH_CLIP_CONTROL);
    }

    #[test]
    fn the_page_options_are_the_ones_set_last() {
        //Arrange
        let options = PageGpuOptions { power_preference: wgpu::PowerPreference::HighPerformance, optional_features: wgpu::Features::TIMESTAMP_QUERY, ..PageGpuOptions::default() };

        //Act
        set_page_gpu_options(options.clone());
        let current = PAGE_GPU_OPTIONS.with(|current| current.borrow().clone());

        //Assert
        assert_eq!(current, options);
    }

    /// The page's request is under way, asked by somebody else than the test's boundaries.
    fn the_page_is_asking() {
        PAGE_GPU.with(|shared| shared.settle(State::Asking(Vec::new())));
    }

    /// The browser answers the page's request: no WebGPU.
    fn the_browser_has_no_webgpu() {
        PAGE_GPU.with(|shared| shared.settle(State::Answered(Err(GpuUnavailable::NoAdapter))));
    }

    /// The part of the page that needs WebGPU, in these tests.
    #[component]
    fn Part() -> Element {
        rsx! { canvas {} }
    }

    #[test]
    fn outside_a_browser_the_page_is_never_answered() {
        //Arrange
        fn page() -> Element {
            rsx! { WebGpuBoundary { pending: rsx! { p { "wait" } }, fallback: |_| rsx! { p { "no" } }, Part {} } }
        }
        let mut page = TestPage::new(page);
        let before = page.html();

        //Act
        page.settle();

        //Assert
        assert_eq!(before, "<p>wait</p>");
        assert_eq!(page.html(), "<p>wait</p>", "the state a page is prepared in");
        assert!(PAGE_GPU.with(SharedAnswer::answered).is_none());
    }

    #[test]
    fn a_page_that_is_being_attached_is_the_page_without_an_answer() {
        //Arrange
        fn page() -> Element {
            rsx! { WebGpuBoundary { pending: rsx! { p { "wait" } }, fallback: |_| rsx! { p { "no" } }, Part {} } }
        }
        let drawn_ahead = TestPage::new(page).html();
        let _attaching = Attaching::begin();

        //Act
        let mut page = TestPage::new(page);
        page.settle();

        //Assert
        assert_eq!(page.html(), drawn_ahead);
        assert!(PAGE_GPU.with(SharedAnswer::answered).is_none());
    }

    #[test]
    fn the_pages_request_waits_for_the_attach() {
        //Arrange
        let asker = Poller::default();
        let attaching = Attaching::begin();
        let mut request = pin!(request_page(PageGpuOptions::default()));

        //Act
        let while_attaching = asker.poll(request.as_mut()).is_pending();
        drop(attaching);

        //Assert
        assert!(while_attaching);
        assert_eq!(asker.woken(), 1, "the end of the attach lets the request go on");
    }

    #[test]
    fn a_boundary_that_lets_its_device_go_is_drawn_outside_a_browser() {
        //Arrange
        fn page() -> Element {
            rsx! { WebGpuBoundary { when_page_hides: HiddenPage::ReleaseDevice, pending: rsx! { WebGpuPending {} }, Part {} } }
        }

        //Act
        let mut page = TestPage::new(page);
        page.settle();

        //Assert
        assert!(page.html().starts_with("<div id=\"webgpu-pending\">"));
    }

    #[test]
    fn a_boundary_without_pending_shows_nothing_until_the_answer_is_there() {
        //Arrange
        fn page() -> Element {
            rsx! { WebGpuBoundary { fallback: |_| rsx! { p { "no" } }, Part {} } }
        }
        the_page_is_asking();
        let mut page = TestPage::new(page);
        page.settle();
        let asking = page.html();

        //Act
        the_browser_has_no_webgpu();
        page.settle();

        //Assert
        assert_eq!(asking, "");
        assert_eq!(page.html(), "<p>no</p>");
    }

    #[test]
    fn pending_gives_way_to_the_fallback() {
        //Arrange
        fn page() -> Element {
            rsx! { WebGpuBoundary { pending: rsx! { WebGpuPending {} }, fallback: |_| rsx! { p { "no" } }, Part {} } }
        }
        the_page_is_asking();
        let mut page = TestPage::new(page);
        page.settle();
        let asking = page.html();

        //Act
        the_browser_has_no_webgpu();
        page.settle();

        //Assert
        assert!(asking.starts_with("<div id=\"webgpu-pending\">"));
        assert_eq!(page.html(), "<p>no</p>");
    }

    #[test]
    fn pending_gives_way_to_the_not_available_message() {
        //Arrange
        fn page() -> Element {
            rsx! { WebGpuBoundary { pending: rsx! { WebGpuPending {} }, fallback: |reason| rsx! { WebGpuUnavailable { reason } }, Part {} } }
        }
        the_page_is_asking();
        let mut page = TestPage::new(page);
        page.settle();

        //Act
        the_browser_has_no_webgpu();
        page.settle();

        //Assert
        assert_eq!(
            page.html(),
            format!("<div id=\"webgpu-unavailable\" role=\"alert\"><h2>{}</h2><p>{}</p></div>", GpuUnavailable::TITLE, GpuUnavailable::NoAdapter.advice())
        );
    }

    #[test]
    fn pending_gives_way_to_nothing_when_there_is_no_fallback() {
        //Arrange
        fn page() -> Element {
            rsx! { WebGpuBoundary { pending: rsx! { WebGpuPending {} }, Part {} } }
        }
        the_page_is_asking();
        let mut page = TestPage::new(page);
        page.settle();

        //Act
        the_browser_has_no_webgpu();
        page.settle();

        //Assert
        assert_eq!(page.html(), "");
    }

    #[test]
    fn pending_gives_way_to_the_children() {
        //Arrange
        // A device cannot be made on the host, so the area is given a stand-in for the context.
        fn page() -> Element {
            let mut answer = use_signal(|| None::<Result<(), GpuUnavailable>>);
            use_future(move || async move { answer.set(Some(Ok(()))) });
            let state = answer.read();
            area(state.as_ref(), Some(rsx! { WebGpuPending {} }), Some(Callback::new(|_| rsx! { p { "no" } })), |_| rsx! { Part {} })
        }
        let mut page = TestPage::new(page);
        let asking = page.html();

        //Act
        page.settle();

        //Assert
        assert!(asking.starts_with("<div id=\"webgpu-pending\">"));
        assert_eq!(page.html(), "<canvas></canvas>");
    }

    #[test]
    fn the_applications_own_words_stand_beside_the_standard_text() {
        //Arrange
        fn page() -> Element {
            rsx! {
                WebGpuBoundary {
                    pending: rsx! {
                        p { "The pyramid turns slowly." }
                        WebGpuPending {}
                    },
                    Part {}
                }
            }
        }

        //Act
        let html = TestPage::new(page).html();

        //Assert
        assert!(html.starts_with("<p>The pyramid turns slowly.</p><div id=\"webgpu-pending\">"));
    }
}
