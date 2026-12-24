//! Who still needs a texture's or a buffer's memory on the graphics card, so that it is freed when the
//! last of them has gone (and no sooner).
//!
//! In a browser a dropped `wgpu` object frees nothing (codebrix-webgpu's `GpuOwned` says why), so the
//! crate's textures, buffers and query sets are [`GpuOwned`]s. But what an application drops may still
//! be drawn with: a bind group made with the texture, a material, a render target, a render bundle.
//! Each of those therefore HOLDS the memory of what it was made with, as WebGPU's own objects do:
//!
//! - [`HeldTexture`] and [`HeldBuffer`] are the resource as the crate's types keep it. Each is known by
//!   its `wgpu` view or buffer for as long as it lives, so that what is made from that plain `wgpu`
//!   object ([`BindingEntry`](crate::BindingEntry) holds one) finds the memory it must hold
//!   ([`hold_of_view`], [`hold_of_buffer`]);
//! - [`Hold`] is one such claim on the memory, whatever the resource is.
//!
//! A `wgpu` OBJECT HANDED TO THE APPLICATION (a public `handle()`, `view()`) may be kept by it for as
//! long as it likes, and nothing here would know: from then on the memory is left to the browser's
//! garbage collector, as it was before ([`GpuOwned::leave_to_browser`]). So the crate's own code reads
//! the plain object through the `raw` methods, which hand nothing out.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::rc::{Rc, Weak};

use codebrix_webgpu::{GpuMemory, GpuOwned};

/// Something that owns memory on the graphics card, whatever it is.
trait Memory {
    fn leave_to_browser(&self);
}

impl<T: GpuMemory> Memory for GpuOwned<T> {
    fn leave_to_browser(&self) {
        GpuOwned::leave_to_browser(self);
    }
}

/// A claim on a resource's memory: it is not freed while the claim lives.
#[derive(Clone)]
pub(crate) struct Hold(Rc<dyn Memory>);

impl Hold {
    /// A claim on `memory`.
    pub(crate) fn on<T: GpuMemory>(memory: &GpuOwned<T>) -> Hold {
        Hold(Rc::new(memory.clone()))
    }

    /// Leaves the memory to the browser from now on: a `wgpu` object that uses it was handed out.
    pub(crate) fn leave_to_browser(&self) {
        self.0.leave_to_browser();
    }
}

impl fmt::Debug for Hold {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Hold")
    }
}

/// What is known by a `wgpu` object, for as long as its owner lives.
struct Known<K> {
    memory: HashMap<K, Weak<dyn Memory>>,
}

impl<K: std::hash::Hash + Eq> Known<K> {
    fn new() -> Known<K> {
        Known { memory: HashMap::new() }
    }

    fn learn(&mut self, key: K, hold: &Hold) {
        self.memory.insert(key, Rc::downgrade(&hold.0));
    }

    fn forget(&mut self, key: &K) {
        self.memory.remove(key);
    }

    fn hold(&self, key: &K) -> Option<Hold> {
        self.memory.get(key).and_then(Weak::upgrade).map(Hold)
    }
}

thread_local! {
    static VIEWS: RefCell<Known<wgpu::TextureView>> = RefCell::new(Known::new());
    static BUFFERS: RefCell<Known<wgpu::Buffer>> = RefCell::new(Known::new());
}

/// A claim on the memory behind a view, when it is the view of a texture of the crate's that still
/// lives; None for any other view (the application's own).
pub(crate) fn hold_of_view(view: &wgpu::TextureView) -> Option<Hold> {
    VIEWS.with(|known| known.borrow().hold(view))
}

/// A claim on a buffer's memory, when it is a buffer of the crate's that still lives.
pub(crate) fn hold_of_buffer(buffer: &wgpu::Buffer) -> Option<Hold> {
    BUFFERS.with(|known| known.borrow().hold(buffer))
}

/// True while the texture this view belongs to lives. A cache of bind groups by view drops the
/// entries of views that are gone: nobody can ask for them any more.
pub(crate) fn is_view_alive(view: &wgpu::TextureView) -> bool {
    VIEWS.with(|known| known.borrow().memory.contains_key(view))
}

/// A texture's memory with one view of it. Clones, and [`HeldTexture::with_view`], share the memory.
#[derive(Clone)]
pub(crate) struct HeldTexture {
    memory: GpuOwned<wgpu::Texture>,
    view: Rc<HeldView>,
}

/// A view of a texture, known by itself while it lives.
struct HeldView {
    view: wgpu::TextureView,
    /// The claim the view is known with.
    _hold: Hold,
}

impl Drop for HeldView {
    fn drop(&mut self) {
        let _ = VIEWS.try_with(|known| known.borrow_mut().forget(&self.view));
    }
}

impl HeldTexture {
    /// Takes a texture over, with its default view.
    pub(crate) fn new(texture: wgpu::Texture, view: wgpu::TextureView) -> HeldTexture {
        HeldTexture::known(GpuOwned::new(texture), view)
    }

    /// A texture somebody else made and may keep: its memory is never freed from here, except by
    /// `destroy`.
    pub(crate) fn wrapped(texture: wgpu::Texture, view: wgpu::TextureView) -> HeldTexture {
        let held = HeldTexture::new(texture, view);
        held.memory.leave_to_browser();
        held
    }

    fn known(memory: GpuOwned<wgpu::Texture>, view: wgpu::TextureView) -> HeldTexture {
        let hold = Hold::on(&memory);
        VIEWS.with(|known| known.borrow_mut().learn(view.clone(), &hold));
        HeldTexture { memory, view: Rc::new(HeldView { view, _hold: hold }) }
    }

    /// The same memory seen through another view.
    pub(crate) fn with_view(&self, view: wgpu::TextureView) -> HeldTexture {
        HeldTexture::known(self.memory.clone(), view)
    }

    /// The `wgpu` texture, for the crate's own use in the current frame.
    pub(crate) fn raw(&self) -> &wgpu::Texture {
        &self.memory
    }

    /// The view, for the crate's own use in the current frame.
    pub(crate) fn raw_view(&self) -> &wgpu::TextureView {
        &self.view.view
    }

    /// The `wgpu` texture, handed to the application.
    pub(crate) fn hand_out(&self) -> &wgpu::Texture {
        self.memory.leave_to_browser();
        &self.memory
    }

    /// The view, handed to the application.
    pub(crate) fn hand_out_view(&self) -> &wgpu::TextureView {
        self.memory.leave_to_browser();
        &self.view.view
    }

    /// Frees the memory now, whoever holds it.
    pub(crate) fn destroy(&self) {
        self.memory.destroy();
    }
}

/// A buffer's memory, the buffer known by itself while this lives.
pub(crate) struct HeldBuffer {
    memory: GpuOwned<wgpu::Buffer>,
    /// The claim the buffer is known with.
    _hold: Hold,
}

impl HeldBuffer {
    /// Takes a buffer over.
    pub(crate) fn new(buffer: wgpu::Buffer) -> HeldBuffer {
        let memory = GpuOwned::new(buffer);
        let hold = Hold::on(&memory);
        BUFFERS.with(|known| known.borrow_mut().learn((*memory).clone(), &hold));
        HeldBuffer { memory, _hold: hold }
    }

    /// A buffer somebody else made and may keep.
    pub(crate) fn wrapped(buffer: wgpu::Buffer) -> HeldBuffer {
        let held = HeldBuffer::new(buffer);
        held.memory.leave_to_browser();
        held
    }

    /// The `wgpu` buffer, for the crate's own use in the current frame.
    pub(crate) fn raw(&self) -> &wgpu::Buffer {
        &self.memory
    }

    /// The `wgpu` buffer, handed to the application.
    pub(crate) fn hand_out(&self) -> &wgpu::Buffer {
        self.memory.leave_to_browser();
        &self.memory
    }

    /// Frees the memory now, whoever holds it.
    pub(crate) fn destroy(&self) {
        self.memory.destroy();
    }
}

impl Drop for HeldBuffer {
    fn drop(&mut self) {
        let _ = BUFFERS.try_with(|known| known.borrow_mut().forget(self.raw()));
    }
}

#[cfg(test)]
mod tests {
    use std::rc::{Rc, Weak};

    use codebrix_webgpu::{GpuMemory, GpuOwned};

    use super::{Hold, Known};

    /// A resource that is there for as long as somebody holds it.
    #[derive(Clone)]
    struct Resource {
        _there: Rc<()>,
    }

    impl GpuMemory for Resource {
        fn destroy(&self) {}
    }

    /// A resource, and whether it is still there.
    fn resource() -> (GpuOwned<Resource>, Weak<()>) {
        let there = Rc::new(());
        let watched = Rc::downgrade(&there);
        (GpuOwned::new(Resource { _there: there }), watched)
    }

    #[test]
    fn what_is_made_from_a_known_object_keeps_its_memory_after_the_owner_has_gone() {
        //Arrange
        let (memory, there) = resource();
        let mut known = Known::<u32>::new();
        let owners = Hold::on(&memory);
        known.learn(7, &owners);

        //Act
        let bind_groups = known.hold(&7);
        drop((memory, owners));
        known.forget(&7);
        let while_held = there.strong_count();
        drop(bind_groups);

        //Assert
        assert_eq!(while_held, 1);
        assert_eq!(there.strong_count(), 0, "the last user has gone");
    }

    #[test]
    fn knowing_an_object_does_not_keep_its_memory() {
        //Arrange
        let (memory, there) = resource();
        let mut known = Known::<u32>::new();
        let owners = Hold::on(&memory);
        known.learn(7, &owners);

        //Act
        drop((memory, owners));

        //Assert
        assert_eq!(there.strong_count(), 0);
        assert!(known.hold(&7).is_none());
    }

    #[test]
    fn an_object_of_the_applications_own_is_not_held() {
        let known = Known::<u32>::new();
        assert!(known.hold(&1).is_none());
    }
}
