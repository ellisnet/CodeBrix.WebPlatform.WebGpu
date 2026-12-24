//! [`GpuBindGroupLayout`] and [`GpuBindGroup`]: the layout of a set of bindings and a set that
//! follows it (C#: `GpuBindGroupLayout`, `GpuBindGroup`).

use std::rc::Rc;

use crate::internal::held_memory::Hold;
use crate::resources::BindingLayoutEntry;

/// A bind-group layout and the entries it was made from (C#: `GpuBindGroupLayout`). Clone it to
/// share it (the clones are the same layout).
#[derive(Clone, Debug)]
pub struct GpuBindGroupLayout {
    handle: wgpu::BindGroupLayout,
    entries: Rc<Vec<BindingLayoutEntry>>,
    label: Option<String>,
}

impl GpuBindGroupLayout {
    pub(crate) fn new(handle: wgpu::BindGroupLayout, entries: &[BindingLayoutEntry], label: Option<&str>) -> GpuBindGroupLayout {
        GpuBindGroupLayout { handle, entries: Rc::new(entries.to_vec()), label: label.map(str::to_string) }
    }

    /// The `wgpu` layout (C#: `Handle`).
    pub fn handle(&self) -> &wgpu::BindGroupLayout {
        &self.handle
    }

    /// The entries (C#: `Entries`; empty for a layout taken from a pipeline, whose entries the
    /// shader decides).
    pub fn entries(&self) -> &[BindingLayoutEntry] {
        &self.entries
    }

    /// The label (C#: `Label`).
    pub fn label(&self) -> Option<&str> {
        self.label.as_deref()
    }
}

/// A bind group: the resources one group of a shader's bindings uses (C#: `GpuBindGroup`). It holds
/// the memory of the textures and buffers it was made with, so they may be dropped before it.
#[derive(Clone, Debug)]
pub struct GpuBindGroup {
    handle: wgpu::BindGroup,
    layout: GpuBindGroupLayout,
    label: Option<String>,
    holds: Rc<Vec<Hold>>,
}

impl GpuBindGroup {
    pub(crate) fn new(handle: wgpu::BindGroup, layout: GpuBindGroupLayout, label: Option<&str>, holds: Vec<Hold>) -> GpuBindGroup {
        GpuBindGroup { handle, layout, label: label.map(str::to_string), holds: Rc::new(holds) }
    }

    /// The same group without its claims on the memory of what it binds.
    pub(crate) fn without_holds(self) -> GpuBindGroup {
        GpuBindGroup { holds: Rc::new(Vec::new()), ..self }
    }

    /// The `wgpu` bind group (C#: `Handle`). The application may keep a clone of it, so from this call
    /// on the memory of the textures and buffers it binds is left to the browser when they are dropped.
    pub fn handle(&self) -> &wgpu::BindGroup {
        self.holds.iter().for_each(Hold::leave_to_browser);
        &self.handle
    }

    /// The `wgpu` bind group, for the crate's own use in the current frame.
    pub(crate) fn raw(&self) -> &wgpu::BindGroup {
        &self.handle
    }

    /// The claims on the memory of what it binds.
    pub(crate) fn holds(&self) -> &[Hold] {
        &self.holds
    }

    /// The layout it follows (C#: `Layout`).
    pub fn layout(&self) -> &GpuBindGroupLayout {
        &self.layout
    }

    /// The label (C#: `Label`).
    pub fn label(&self) -> Option<&str> {
        self.label.as_deref()
    }
}
