use std::{
    cell::RefCell,
    collections::HashMap,
    rc::{Rc, Weak},
};

use wl_proxy::{
    object::ObjectCoreApi,
    protocols::wayland::{
        wl_output::{WlOutput, WlOutputHandler, WlOutputMode, WlOutputSubpixel, WlOutputTransform},
        wl_surface::WlSurface,
    },
};

const FAKE_OUTPUT_NAME: &str = "Internal display";

#[derive(Default)]
pub struct MonitorPrivacyState {
    fake_outputs: RefCell<HashMap<u64, FakeOutput>>,
    host_outputs: RefCell<HashMap<u32, HostOutput>>,
    surfaces: RefCell<HashMap<u64, TrackedSurface>>,
}

struct FakeOutput {
    object: Rc<WlOutput>,
    initialized: bool,
}

struct HostOutput {
    object: Rc<WlOutput>,
    scale: i32,
    initialized: bool,
}

struct TrackedSurface {
    surface: Weak<WlSurface>,
    entered: Vec<u64>,
}

impl MonitorPrivacyState {
    pub fn add_host_output(&self, name: u32, object: Rc<WlOutput>) {
        let initialized = object.version() < WlOutput::MSG__DONE__SINCE;
        self.host_outputs.borrow_mut().insert(
            name,
            HostOutput {
                object,
                scale: 1,
                initialized,
            },
        );
        self.broadcast_scale();
    }

    pub fn set_host_scale(&self, name: u32, scale: i32) {
        let initialized = {
            let mut outputs = self.host_outputs.borrow_mut();
            let Some(output) = outputs.get_mut(&name) else {
                return;
            };
            output.scale = scale.max(1);
            output.initialized
        };
        if initialized {
            self.broadcast_scale();
        }
    }

    fn finish_host_output(&self, name: u32) {
        {
            let mut outputs = self.host_outputs.borrow_mut();
            let Some(output) = outputs.get_mut(&name) else {
                return;
            };
            if output.initialized {
                return;
            }
            output.initialized = true;
        }
        self.broadcast_scale();
    }

    pub fn remove_host_output(&self, name: u32) -> Option<Rc<WlOutput>> {
        let output = self
            .host_outputs
            .borrow_mut()
            .remove(&name)
            .map(|output| output.object);
        if output.is_some() {
            self.broadcast_scale();
        }
        output
    }

    fn has_unknown_host_outputs(&self) -> bool {
        self.host_outputs
            .borrow()
            .values()
            .any(|output| !output.initialized)
    }

    fn max_scale(&self) -> i32 {
        self.host_outputs
            .borrow()
            .values()
            .map(|output| output.scale)
            .max()
            .unwrap_or(1)
            .max(1)
    }

    fn broadcast_scale(&self) {
        if self.has_unknown_host_outputs() {
            return;
        }
        let scale = self.max_scale();
        for output in self.fake_outputs.borrow_mut().values_mut() {
            if !output.initialized {
                send_output_properties(&output.object, scale);
                output.initialized = true;
                self.enter_surfaces(&output.object);
            } else if output.object.version() >= WlOutput::MSG__SCALE__SINCE {
                output.object.send_scale(scale);
                output.object.send_done();
            }
        }
        let surfaces: Vec<_> = self
            .surfaces
            .borrow()
            .values()
            .filter_map(|tracked| tracked.surface.upgrade())
            .collect();
        for surface in surfaces {
            send_surface_scale(&surface, scale);
        }
    }

    pub fn add_surface(&self, surface: &Rc<WlSurface>) {
        let id = surface.unique_id();
        self.surfaces
            .borrow_mut()
            .entry(id)
            .or_insert_with(|| TrackedSurface {
                surface: Rc::downgrade(surface),
                entered: Vec::new(),
            });
        let outputs: Vec<_> = self
            .fake_outputs
            .borrow()
            .values()
            .filter(|output| output.initialized)
            .map(|output| output.object.clone())
            .collect();
        let mut surfaces = self.surfaces.borrow_mut();
        let Some(tracked) = surfaces.get_mut(&id) else {
            return;
        };
        for output in outputs {
            let output_id = output.unique_id();
            if tracked.entered.contains(&output_id) {
                continue;
            }
            tracked.entered.push(output_id);
            surface.send_enter(&output);
        }
        if !self.has_unknown_host_outputs() {
            send_surface_scale(surface, self.max_scale());
        }
    }

    pub fn remove_surface(&self, surface: &Rc<WlSurface>) {
        let id = surface.unique_id();
        self.surfaces.borrow_mut().remove(&id);
    }

    pub fn add_fake_output(&self, output: &Rc<WlOutput>) {
        let initialized = !self.has_unknown_host_outputs();
        if initialized {
            send_output_properties(output, self.max_scale());
        }
        self.fake_outputs.borrow_mut().insert(
            output.unique_id(),
            FakeOutput {
                object: output.clone(),
                initialized,
            },
        );
        if initialized {
            self.enter_surfaces(output);
        }
    }

    fn enter_surfaces(&self, output: &Rc<WlOutput>) {
        let id = output.unique_id();
        let mut surfaces = self.surfaces.borrow_mut();
        surfaces.retain(|_, tracked| tracked.surface.strong_count() > 0);
        for tracked in surfaces.values_mut() {
            if tracked.entered.contains(&id) {
                continue;
            }
            if let Some(surface) = tracked.surface.upgrade() {
                tracked.entered.push(id);
                surface.send_enter(output);
            }
        }
    }

    pub fn remove_fake_output(&self, output: &Rc<WlOutput>) {
        let id = output.unique_id();
        self.fake_outputs.borrow_mut().remove(&id);
        for tracked in self.surfaces.borrow_mut().values_mut() {
            tracked.entered.retain(|entered| *entered != id);
        }
    }
}

fn send_surface_scale(surface: &Rc<WlSurface>, scale: i32) {
    if surface.version() >= WlSurface::MSG__PREFERRED_BUFFER_SCALE__SINCE {
        surface.send_preferred_buffer_scale(scale);
    }
}

fn send_output_properties(output: &Rc<WlOutput>, scale: i32) {
    output.send_geometry(
        0,
        0,
        0,
        0,
        WlOutputSubpixel::UNKNOWN,
        FAKE_OUTPUT_NAME,
        FAKE_OUTPUT_NAME,
        WlOutputTransform::NORMAL,
    );
    output.send_mode(WlOutputMode::CURRENT, 1920, 1080, 60_000);
    if output.version() >= WlOutput::MSG__SCALE__SINCE {
        output.send_scale(scale);
    }
    if output.version() >= WlOutput::MSG__NAME__SINCE {
        output.send_name(FAKE_OUTPUT_NAME);
        output.send_description(FAKE_OUTPUT_NAME);
    }
    if output.version() >= WlOutput::MSG__DONE__SINCE {
        output.send_done();
    }
}

pub struct HostOutputHandler {
    state: Weak<MonitorPrivacyState>,
    name: u32,
}

impl HostOutputHandler {
    pub fn new(state: &Rc<MonitorPrivacyState>, name: u32) -> Self {
        Self {
            state: Rc::downgrade(state),
            name,
        }
    }
}

impl WlOutputHandler for HostOutputHandler {
    fn handle_scale(&mut self, _slf: &Rc<WlOutput>, factor: i32) {
        if let Some(state) = self.state.upgrade() {
            state.set_host_scale(self.name, factor);
        }
    }

    fn handle_done(&mut self, _slf: &Rc<WlOutput>) {
        if let Some(state) = self.state.upgrade() {
            state.finish_host_output(self.name);
        }
    }
}

pub struct FakeOutputHandler {
    state: Weak<MonitorPrivacyState>,
}

impl FakeOutputHandler {
    pub fn new(state: &Rc<MonitorPrivacyState>) -> Self {
        Self {
            state: Rc::downgrade(state),
        }
    }
}

impl WlOutputHandler for FakeOutputHandler {
    fn handle_release(&mut self, slf: &Rc<WlOutput>) {
        if let Some(state) = self.state.upgrade() {
            state.remove_fake_output(slf);
        }
        slf.delete_id();
    }
}
