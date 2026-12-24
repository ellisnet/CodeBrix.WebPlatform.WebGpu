//! Giving GPU memory back: [`GpuOwned`], a texture, buffer or query set whose memory is freed when
//! its last holder is gone, and the one place that frees it.
//!
//! WHY IT IS NEEDED. In a browser, dropping a `wgpu` texture or buffer frees NOTHING: `wgpu` lets
//! go of a JavaScript object, and the memory on the graphics card stays until the browser's garbage
//! collector finds that object. The collector sees a few bytes, not the 64 MB on the card behind
//! them, so it is in no hurry; memory of a scene that has gone can stay for as long as the page
//! does. Only `destroy()` frees at once - and `destroy()` at the wrong moment breaks a frame: work
//! that was recorded with a destroyed texture and is not submitted yet is refused by WebGPU.
//!
//! WHAT HAPPENS HERE. When the last [`GpuOwned`] of a resource is dropped, the resource goes onto
//! the page's one list of what is to be freed. A moment later ([`FREE_AFTER_MS`]), when the frame
//! that may have used it has long been submitted, everything on the list is destroyed together;
//! then each device of the page is handed an empty submission, because a browser gives destroyed
//! memory back only when the device next does something - and after a scene's last frame nothing
//! else would - and one more when the work before it is done. Nothing runs while nothing is dropped,
//! and an application needs no timer of its own.
//!
//! OUTSIDE A BROWSER (a native program that draws with the crates built on this one) `wgpu` itself
//! frees a resource with its last handle, once the work that uses it is done: there a [`GpuOwned`] is
//! that handle and nothing more.

use std::cell::{Cell, RefCell};
use std::fmt;
use std::ops::Deref;
use std::rc::{Rc, Weak};

use crate::context::Parts;

/// How long after the last holder has gone a resource is destroyed, in milliseconds. A frame is
/// recorded and submitted in one go, so any later moment is late enough for the work that used the
/// resource; a tenth of a second also covers a command buffer an application finishes in one task
/// and submits in the next.
pub(crate) const FREE_AFTER_MS: i32 = 100;

/// A `wgpu` resource that holds memory on the graphics card and can give it back before the
/// browser's garbage collector would: a texture, a buffer, a query set.
pub trait GpuMemory: Clone + 'static {
    /// Frees the memory now (WebGPU's `destroy()`). Work submitted before is not harmed; work that
    /// names the resource and is submitted afterwards is refused.
    fn destroy(&self);
}

impl GpuMemory for wgpu::Texture {
    fn destroy(&self) {
        wgpu::Texture::destroy(self);
    }
}

impl GpuMemory for wgpu::Buffer {
    fn destroy(&self) {
        wgpu::Buffer::destroy(self);
    }
}

impl GpuMemory for wgpu::QuerySet {
    fn destroy(&self) {
        wgpu::QuerySet::destroy(self);
    }
}

/// A texture, buffer or query set whose GPU memory is FREED WHEN ITS LAST HOLDER IS DROPPED, soon
/// afterwards and without waiting for the browser's garbage collector. Dropping the plain `wgpu`
/// object frees nothing in a browser (see the module's text in the crate's sources, and THE MEMORY
/// ON THE CARD in AGENT-README.txt).
///
/// Clone it to share it: the clones are holders of the same resource, and the last one frees it. It
/// dereferences to the `wgpu` object, so it is used wherever a reference to that is asked for:
///
/// ```ignore
/// struct Layer { picture: GpuOwned<wgpu::Texture>, view: wgpu::TextureView }
/// // ...
/// let picture = GpuOwned::new(context.device().create_texture(&descriptor));
/// let view = picture.create_view(&wgpu::TextureViewDescriptor::default());
/// ```
///
/// Whoever draws with the resource must hold it, or be held by something that does: a clone of the
/// inner `wgpu` object, a view or a bind group made from it does NOT keep the memory. When such a
/// thing may outlive the holders, say so with [`GpuOwned::leave_to_browser`].
pub struct GpuOwned<T: GpuMemory> {
    held: Rc<Held<T>>,
}

struct Held<T: GpuMemory> {
    resource: T,
    /// False once the memory has been freed by hand, or is left to the browser.
    free_when_dropped: Cell<bool>,
}

impl<T: GpuMemory> GpuOwned<T> {
    /// Takes the resource over: from now on its memory goes with the last holder.
    pub fn new(resource: T) -> GpuOwned<T> {
        GpuOwned { held: Rc::new(Held { resource, free_when_dropped: Cell::new(true) }) }
    }

    /// Frees the memory NOW, whoever still holds the resource. Work recorded with it and not
    /// submitted yet is refused by WebGPU, so call it between frames; dropping the holders needs no
    /// such care.
    pub fn destroy(&self) {
        self.held.free_when_dropped.set(false);
        self.held.resource.destroy();
        nudge_devices();
    }

    /// Leaves the memory to the browser: dropping the holders no longer frees it, and it goes when
    /// the garbage collector finds that nothing uses the resource - what a plain `wgpu` object does.
    /// For a resource whose `wgpu` object, view or bind group was handed to code that may keep it
    /// longer than the holders live.
    pub fn leave_to_browser(&self) {
        self.held.free_when_dropped.set(false);
    }

    /// True when both hold the same resource.
    pub fn is_same(&self, other: &GpuOwned<T>) -> bool {
        Rc::ptr_eq(&self.held, &other.held)
    }
}

impl<T: GpuMemory> Deref for GpuOwned<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.held.resource
    }
}

impl<T: GpuMemory> Clone for GpuOwned<T> {
    fn clone(&self) -> GpuOwned<T> {
        GpuOwned { held: self.held.clone() }
    }
}

impl<T: GpuMemory + fmt::Debug> fmt::Debug for GpuOwned<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("GpuOwned").field(&self.held.resource).finish()
    }
}

impl<T: GpuMemory> Drop for Held<T> {
    fn drop(&mut self) {
        // Outside a browser the resource's own last handle, dropped here, frees it.
        if cfg!(any(target_arch = "wasm32", test)) && self.free_when_dropped.get() {
            let resource = self.resource.clone();
            free_later(Box::new(move || resource.destroy()));
        }
    }
}

thread_local! {
    /// What is to be destroyed at the next [`free_dropped`].
    static DROPPED: RefCell<Vec<Box<dyn FnOnce()>>> = const { RefCell::new(Vec::new()) };
    /// True while a call of [`free_dropped`] is on its way.
    static ON_ITS_WAY: Cell<bool> = const { Cell::new(false) };
}

/// Puts a resource's destruction onto the list and makes sure that the list is worked off.
fn free_later(destroy: Box<dyn FnOnce()>) {
    // `try_with`: a resource dropped while the thread itself ends is the browser's.
    let _ = DROPPED.try_with(|dropped| dropped.borrow_mut().push(destroy));
    let on_its_way = ON_ITS_WAY.try_with(Cell::get).unwrap_or(true);
    if !on_its_way && call_later(free_dropped, FREE_AFTER_MS) {
        ON_ITS_WAY.with(|flag| flag.set(true));
    }
}

/// Destroys everything on the list, then has every device of the page give the memory back.
pub(crate) fn free_dropped() {
    ON_ITS_WAY.with(|flag| flag.set(false));
    // Taken out first: nothing is borrowed while the resources are destroyed.
    let dropped = DROPPED.with(|dropped| std::mem::take(&mut *dropped.borrow_mut()));
    if dropped.is_empty() {
        return;
    }
    for destroy in dropped {
        destroy();
    }
    nudge_devices();
}

thread_local! {
    /// The contexts of the page: whose devices are to give memory back.
    static CONTEXTS: RefCell<Vec<Weak<Parts>>> = const { RefCell::new(Vec::new()) };
}

/// Remembers a context, for as long as it lives, as one whose device frees what is dropped.
pub(crate) fn remember_context(parts: &Rc<Parts>) {
    CONTEXTS.with(|contexts| {
        let mut contexts = contexts.borrow_mut();
        contexts.retain(|context| context.strong_count() > 0);
        contexts.push(Rc::downgrade(parts));
    });
}

/// Has every device of the page give back what was destroyed: an empty submission now, and one more
/// when the work before it is done (a resource that was still in use is given back only then).
pub(crate) fn nudge_devices() {
    // Outside a browser `wgpu` does this itself.
    if !cfg!(target_arch = "wasm32") {
        return;
    }
    for context in contexts_by_device() {
        context.queue.submit(std::iter::empty());
        context.queue.on_submitted_work_done(|| {
            for context in contexts_by_device() {
                context.queue.submit(std::iter::empty());
            }
        });
    }
}

/// One context of each device of the page that is not lost (a lost device holds nothing any more).
fn contexts_by_device() -> Vec<Rc<Parts>> {
    let contexts: Vec<Rc<Parts>> = CONTEXTS.try_with(|contexts| contexts.borrow().iter().filter_map(Weak::upgrade).collect()).unwrap_or_default();
    let mut devices: Vec<Rc<Parts>> = Vec::new();
    for context in contexts {
        if !context.is_lost() && !devices.iter().any(|known| known.device == context.device) {
            devices.push(context);
        }
    }
    devices
}

/// Has the browser call `call` once, after `milliseconds`; false when there is no window to ask.
#[cfg(target_arch = "wasm32")]
fn call_later(call: fn(), milliseconds: i32) -> bool {
    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::JsCast;
    let Some(window) = web_sys::window() else {
        return false;
    };
    let call = Closure::once_into_js(call);
    window.set_timeout_with_callback_and_timeout_and_arguments_0(call.unchecked_ref(), milliseconds).is_ok()
}

/// Outside a browser build nothing is put off (the unit tests work the list off themselves).
#[cfg(not(target_arch = "wasm32"))]
fn call_later(_call: fn(), _milliseconds: i32) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use super::{free_dropped, GpuMemory, GpuOwned};

    /// A resource that counts how often it was destroyed.
    #[derive(Clone, Default)]
    struct Counted(Rc<Cell<u32>>);

    impl GpuMemory for Counted {
        fn destroy(&self) {
            self.0.set(self.0.get() + 1);
        }
    }

    #[test]
    fn a_dropped_resource_is_destroyed_once_and_not_before_the_list_is_worked_off() {
        //Arrange
        let destroyed = Counted::default();
        let owned = GpuOwned::new(destroyed.clone());

        //Act
        drop(owned);
        let at_once = destroyed.0.get();
        free_dropped();
        let later = destroyed.0.get();
        free_dropped();

        //Assert
        assert_eq!(at_once, 0, "work recorded in this task may still name it");
        assert_eq!(later, 1);
        assert_eq!(destroyed.0.get(), 1);
    }

    #[test]
    fn the_last_holder_frees_the_resource() {
        //Arrange
        let destroyed = Counted::default();
        let first = GpuOwned::new(destroyed.clone());
        let second = first.clone();

        //Act
        drop(first);
        free_dropped();
        let while_held = destroyed.0.get();
        drop(second);
        free_dropped();

        //Assert
        assert_eq!(while_held, 0);
        assert_eq!(destroyed.0.get(), 1);
    }

    #[test]
    fn a_resource_destroyed_by_hand_is_not_destroyed_again_when_dropped() {
        //Arrange
        let destroyed = Counted::default();
        let owned = GpuOwned::new(destroyed.clone());

        //Act
        owned.destroy();
        let at_once = destroyed.0.get();
        drop(owned);
        free_dropped();

        //Assert
        assert_eq!(at_once, 1);
        assert_eq!(destroyed.0.get(), 1);
    }

    #[test]
    fn a_resource_left_to_the_browser_is_not_destroyed() {
        //Arrange
        let destroyed = Counted::default();
        let owned = GpuOwned::new(destroyed.clone());
        let holder = owned.clone();

        //Act
        holder.leave_to_browser();
        drop(owned);
        drop(holder);
        free_dropped();

        //Assert
        assert_eq!(destroyed.0.get(), 0);
    }

    #[test]
    fn a_resource_whose_destruction_drops_another_leaves_that_one_for_the_next_time() {
        //Arrange
        #[derive(Clone)]
        struct Nested(Rc<Cell<Option<GpuOwned<Counted>>>>);
        impl GpuMemory for Nested {
            fn destroy(&self) {
                drop(self.0.take());
            }
        }
        let destroyed = Counted::default();
        let outer = GpuOwned::new(Nested(Rc::new(Cell::new(Some(GpuOwned::new(destroyed.clone()))))));

        //Act
        drop(outer);
        free_dropped();
        let first = destroyed.0.get();
        free_dropped();

        //Assert
        assert_eq!(first, 0);
        assert_eq!(destroyed.0.get(), 1);
    }

    #[test]
    fn clones_are_the_same_resource() {
        let owned = GpuOwned::new(Counted::default());
        assert!(owned.is_same(&owned.clone()));
        assert!(!owned.is_same(&GpuOwned::new(Counted::default())));
    }
}
