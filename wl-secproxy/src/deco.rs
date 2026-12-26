use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

use wl_proxy::{
    fixed::Fixed,
    object::{Object, ObjectCoreApi},
    protocols::{
        cursor_shape_v1::wp_cursor_shape_device_v1::{
            WpCursorShapeDeviceV1, WpCursorShapeDeviceV1Shape,
        },
        viewporter::wp_viewport::WpViewport,
        wayland::{
            wl_buffer::WlBuffer,
            wl_pointer::WlPointerButtonState,
            wl_seat::WlSeat,
            wl_subsurface::WlSubsurface,
            wl_surface::{WlSurface, WlSurfaceHandler},
        },
        xdg_decoration_unstable_v1::zxdg_toplevel_decoration_v1::ZxdgToplevelDecorationV1,
        xdg_shell::xdg_toplevel::{XdgToplevel, XdgToplevelResizeEdge},
    },
};

use crate::{
    ProxyError,
    buffer::SimpleBufferPool,
    globals::Globals,
    util::{Bounds, Edges, MAX_UNION_DIM},
};

#[derive(Default, Debug, Clone, PartialEq)]
struct DecoParams {
    prefers_ssd: bool,
    is_active: bool,
    is_fullscreen: bool,
    bounds: Bounds,
    restricted_edges: Edges<bool>,
}

pub struct Deco {
    last_params: RefCell<DecoParams>,
    next_params: RefCell<DecoParams>,
    border_size: i32,

    wl_surface: Rc<WlSurface>,
    viewport: Rc<WpViewport>,
    subsurface: Rc<WlSubsurface>,
    commit_parent: Option<Weak<WlSurface>>,
    toplevel: Option<Rc<XdgToplevel>>,
    toplevel_decoration: RefCell<Option<Rc<ZxdgToplevelDecorationV1>>>,
    pool: RefCell<SimpleBufferPool>,
    buffer: RefCell<Option<Rc<WlBuffer>>>,
    color: Cell<Option<u32>>,
    globals: Rc<Globals>,
}

impl Deco {
    fn resize_anchor(&self, x: i32, y: i32) -> XdgToplevelResizeEdge {
        let params = self.last_params.borrow();
        let n = y < self.border_size;
        let e = x >= params.bounds.width + self.border_size;
        let w = x < self.border_size;
        let s = y >= params.bounds.height + self.border_size;
        if n && e && !params.restricted_edges.top && !params.restricted_edges.right {
            XdgToplevelResizeEdge::TOP_RIGHT
        } else if n && w && !params.restricted_edges.top && !params.restricted_edges.left {
            XdgToplevelResizeEdge::TOP_LEFT
        } else if s && e && !params.restricted_edges.bottom && !params.restricted_edges.right {
            XdgToplevelResizeEdge::BOTTOM_RIGHT
        } else if s && w && !params.restricted_edges.bottom && !params.restricted_edges.left {
            XdgToplevelResizeEdge::BOTTOM_LEFT
        } else if n && !params.restricted_edges.top {
            XdgToplevelResizeEdge::TOP
        } else if e && !params.restricted_edges.right {
            XdgToplevelResizeEdge::RIGHT
        } else if w && !params.restricted_edges.left {
            XdgToplevelResizeEdge::LEFT
        } else if s && !params.restricted_edges.bottom {
            XdgToplevelResizeEdge::BOTTOM
        } else {
            XdgToplevelResizeEdge::NONE
        }
    }
}

fn resize_cursor(anchor: XdgToplevelResizeEdge) -> WpCursorShapeDeviceV1Shape {
    match anchor {
        XdgToplevelResizeEdge::TOP_LEFT => WpCursorShapeDeviceV1Shape::NW_RESIZE,
        XdgToplevelResizeEdge::TOP_RIGHT => WpCursorShapeDeviceV1Shape::NE_RESIZE,
        XdgToplevelResizeEdge::BOTTOM_LEFT => WpCursorShapeDeviceV1Shape::SW_RESIZE,
        XdgToplevelResizeEdge::BOTTOM_RIGHT => WpCursorShapeDeviceV1Shape::SE_RESIZE,
        XdgToplevelResizeEdge::TOP => WpCursorShapeDeviceV1Shape::N_RESIZE,
        XdgToplevelResizeEdge::LEFT => WpCursorShapeDeviceV1Shape::W_RESIZE,
        XdgToplevelResizeEdge::RIGHT => WpCursorShapeDeviceV1Shape::E_RESIZE,
        XdgToplevelResizeEdge::BOTTOM => WpCursorShapeDeviceV1Shape::S_RESIZE,
        _ => WpCursorShapeDeviceV1Shape::DEFAULT,
    }
}

pub struct DecoSurface(Rc<Deco>);

impl WlSurfaceHandler for DecoSurface {}

impl DecoSurface {
    pub fn pointer_motion(
        &self,
        serial: u32,
        surface_x: Fixed,
        surface_y: Fixed,
        cursor_shape: Option<&Rc<WpCursorShapeDeviceV1>>,
    ) {
        if self.0.toplevel.is_none() {
            return;
        }
        let x = surface_x.to_i32_round_towards_nearest();
        let y = surface_y.to_i32_round_towards_nearest();
        if let Some(cursor_shape) = cursor_shape {
            cursor_shape.send_set_shape(serial, resize_cursor(self.0.resize_anchor(x, y)));
        }
    }

    pub fn pointer_button(
        &self,
        seat: &Rc<WlSeat>,
        serial: u32,
        surface_x: Fixed,
        surface_y: Fixed,
        button: u32,
        state: WlPointerButtonState,
    ) {
        let Some(toplevel) = &self.0.toplevel else {
            return;
        };
        let x = surface_x.to_i32_round_towards_nearest();
        let y = surface_y.to_i32_round_towards_nearest();
        let anchor = self.0.resize_anchor(x, y);
        const BTN_LEFT: u32 = 0x110;
        if button != BTN_LEFT {
            return;
        }
        if state == WlPointerButtonState::PRESSED {
            if anchor == XdgToplevelResizeEdge::NONE {
                toplevel.send_move(seat, serial);
            } else {
                toplevel.send_resize(seat, serial, anchor);
            }
        }
    }
}

impl Deco {
    fn top_size(&self, params: &DecoParams) -> i32 {
        if params.prefers_ssd && !params.is_fullscreen {
            self.border_size + 24
        } else {
            self.border_size
        }
    }

    fn last_top_size(&self) -> i32 {
        self.top_size(&self.last_params.borrow())
    }

    pub fn new(
        host_surface: &Rc<WlSurface>,
        toplevel: Option<&Rc<XdgToplevel>>,
        globals: &Rc<Globals>,
    ) -> Result<Rc<Deco>, ProxyError> {
        Self::new_inner(host_surface, toplevel, globals, false)
    }

    pub fn new_extension(parent: &Deco, globals: &Rc<Globals>) -> Result<Rc<Deco>, ProxyError> {
        Self::new_inner(&parent.wl_surface, None, globals, true)
    }

    fn new_inner(
        host_surface: &Rc<WlSurface>,
        toplevel: Option<&Rc<XdgToplevel>>,
        globals: &Rc<Globals>,
        commit_parent: bool,
    ) -> Result<Rc<Deco>, ProxyError> {
        let wl_surface = globals.wl_compositor.new_send_create_surface();
        log::debug!("creating deco for surface {host_surface:?} -> {wl_surface:?}");
        wl_surface.set_forward_to_client(false);
        let viewport = globals.wp_viewporter.new_send_get_viewport(&wl_surface);
        viewport.set_forward_to_client(false);
        let subsurface = globals
            .wl_subcompositor
            .new_send_get_subsurface(&wl_surface, host_surface);
        subsurface.set_forward_to_client(false);
        subsurface.send_place_below(host_surface);
        subsurface.send_set_desync();
        let pool = SimpleBufferPool::new(globals, 1, 1)?;
        let deco = Rc::new(Deco {
            last_params: RefCell::new(Default::default()),
            next_params: RefCell::new(Default::default()),
            border_size: i32::from(globals.config.thickness),
            wl_surface: wl_surface.clone(),
            viewport,
            subsurface,
            commit_parent: if commit_parent {
                Some(Rc::downgrade(host_surface))
            } else {
                None
            },
            toplevel: toplevel.cloned(),
            toplevel_decoration: RefCell::new(None),
            pool: RefCell::new(pool),
            buffer: RefCell::new(None),
            color: Cell::new(None),
            globals: globals.clone(),
        });
        wl_surface.set_handler(DecoSurface(deco.clone()));
        Ok(deco)
    }

    pub fn to_deco_surface_local(&self, bounds: Bounds) -> Bounds {
        let params = self.last_params.borrow();
        let top = self.top_size(&params);
        let origin = (
            params.bounds.x.saturating_sub(self.border_size),
            params.bounds.y.saturating_sub(top),
        );
        Bounds {
            x: bounds.x.saturating_sub(origin.0),
            y: bounds.y.saturating_sub(origin.1),
            width: bounds.width,
            height: bounds.height,
        }
    }

    pub fn set_union_bounds(&self, bounds: Bounds) {
        self.next_params.borrow_mut().bounds = bounds;
    }

    pub fn set_toplevel_decoration(&self, decoration: &Rc<ZxdgToplevelDecorationV1>) {
        *self.toplevel_decoration.borrow_mut() = Some(decoration.clone());
    }

    pub fn destroy(&self) {
        if let Some(decoration) = self.toplevel_decoration.borrow_mut().take() {
            let _ = decoration.try_send_destroy();
        }
        let _ = self.subsurface.try_send_destroy();
        let _ = self.viewport.try_send_destroy();
        let _ = self.wl_surface.try_send_destroy();
        // Break the Deco <-> DecoSurface handler reference cycle so the
        // pool's memfd and mapping are released once the last owner drops.
        self.wl_surface.unset_handler();
        if let Some(buf) = self.buffer.borrow_mut().take() {
            let _ = buf.try_send_destroy();
        }
        self.pool.borrow().destroy();
    }

    pub fn is_active(&self) -> bool {
        self.last_params.borrow().is_active
    }

    pub fn handle_window_geometry(
        &self,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    ) -> (i32, i32, i32, i32) {
        log::debug!(
            "decoration {:?} handling geometry {width}x{height} @ {x},{y}",
            self.wl_surface
        );
        let width = width.saturating_add(self.border_size * 2);
        let height = height
            .saturating_add(self.last_top_size())
            .saturating_add(self.border_size);
        // XXX: it's not good that we use the last state here!! Gotta buffer the geometry until commit and send on pre-commit?
        (
            x.saturating_sub(self.border_size),
            y.saturating_sub(self.last_top_size()),
            width,
            height,
        )
    }

    pub fn set_restricted_edges(&self, edges: Edges<bool>) {
        let mut params = self.next_params.borrow_mut();
        params.restricted_edges = edges;
    }

    pub fn set_active(&self, is_active: bool) {
        let mut params = self.next_params.borrow_mut();
        params.is_active = is_active;
    }

    pub fn set_fullscreen(&self, is_fullscreen: bool) {
        let mut params = self.next_params.borrow_mut();
        params.is_fullscreen = is_fullscreen;
    }

    pub fn set_prefers_ssd(&self, prefers_ssd: bool) {
        let mut params = self.next_params.borrow_mut();
        params.prefers_ssd = prefers_ssd;
    }

    pub fn handle_commit(&self) -> Result<(), ProxyError> {
        self.draw()
    }

    pub fn transform_configure(&self, width: i32, height: i32) -> (i32, i32) {
        (
            width.saturating_sub(self.border_size * 2),
            height
                .saturating_sub(self.last_top_size())
                .saturating_sub(self.border_size),
        )
    }

    pub fn transform_size(&self, width: i32, height: i32) -> (i32, i32) {
        (
            width.saturating_add(self.border_size * 2),
            height
                .saturating_add(self.last_top_size())
                .saturating_add(self.border_size),
        )
    }

    pub fn transform_anchor(&self, x: i32, y: i32) -> (i32, i32) {
        (
            x.saturating_add(self.border_size),
            y.saturating_add(self.last_top_size()),
        )
    }

    pub fn untransform_anchor(&self, x: i32, y: i32) -> (i32, i32) {
        (
            x.saturating_sub(self.border_size),
            y.saturating_sub(self.last_top_size()),
        )
    }

    fn draw(&self) -> Result<(), ProxyError> {
        let params = self.next_params.borrow();
        if *params == *self.last_params.borrow() {
            log::debug!("decoration {:?} unchanged", self.wl_surface);
            return Ok(());
        }
        let bounds = &params.bounds;
        if bounds.width <= 0 || bounds.height <= 0 {
            return Ok(());
        }
        log::debug!(
            "decoration {:?} changed to {params:?}, drawing",
            self.wl_surface
        );
        self.last_params.replace(params.clone());
        let (width, height) = self.transform_size(bounds.width, bounds.height);
        let (width, height) = (
            width.clamp(0, MAX_UNION_DIM + self.border_size * 2),
            height.clamp(0, MAX_UNION_DIM + self.last_top_size() + self.border_size),
        );

        let bg_argb = self.globals.config.background.to_argb8888(params.is_active);
        if self.color.get() != Some(bg_argb) {
            let buf = self.create_pixel_buffer(bg_argb)?;
            self.wl_surface.send_attach(Some(&buf), 0, 0);
            if let Some(old) = self.buffer.replace(Some(buf)) {
                let _ = old.try_send_destroy();
            }
            self.color.set(Some(bg_argb));
        }
        self.viewport.send_set_destination(width, height);
        self.wl_surface.send_damage(0, 0, width, height);
        let b = self.border_size;
        let t = self.last_top_size();
        let input = self.globals.wl_compositor.new_send_create_region();
        input.set_forward_to_client(false);
        if self.toplevel.is_some() {
            input.send_add(0, 0, width, t);
            input.send_add(0, 0, b, height);
            input.send_add(width - b, 0, b, height);
            input.send_add(0, height - b, width, b);
        }
        self.wl_surface.send_set_input_region(Some(&input));
        input.send_destroy();
        let opaque = self.globals.wl_compositor.new_send_create_region();
        opaque.set_forward_to_client(false);
        opaque.send_add(0, 0, width, height);
        self.wl_surface.send_set_opaque_region(Some(&opaque));
        opaque.send_destroy();
        self.subsurface
            .send_set_position(bounds.x - b, bounds.y - t);
        if let Some(parent) = self.commit_parent.as_ref().and_then(Weak::upgrade) {
            parent.send_commit();
        }
        self.wl_surface.send_commit();
        Ok(())
    }

    fn create_pixel_buffer(&self, argb: u32) -> Result<Rc<WlBuffer>, ProxyError> {
        if let Some(mgr) = &self.globals.wp_single_pixel_buffer_manager_v1 {
            let expand = |c: u32| c * 0x0101_0101;
            let buf = mgr.new_send_create_u32_rgba_buffer(
                expand((argb >> 16) & 0xff),
                expand((argb >> 8) & 0xff),
                expand(argb & 0xff),
                expand((argb >> 24) & 0xff),
            );
            buf.set_forward_to_client(false);
            return Ok(buf);
        }
        let mut pool = self.pool.borrow_mut();
        let (buf, map) = pool.buffer(1, 1)?;
        // SAFETY: The mapping is 4 bytes and properly aligned for u32 access.
        let (pre, pix, post) = unsafe { map.align_to_mut::<u32>() };
        assert!(pre.is_empty() && post.is_empty());
        pix[0] = argb;
        Ok(buf)
    }
}
