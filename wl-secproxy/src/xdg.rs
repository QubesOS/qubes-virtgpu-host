use std::rc::Rc;

use wl_proxy::{
    fixed::Fixed,
    object::{ObjectCoreApi, ObjectUtils},
    protocols::{
        viewporter::{
            wp_viewport::{WpViewport, WpViewportHandler},
            wp_viewporter::{WpViewporter, WpViewporterHandler},
        },
        wayland::{
            wl_buffer::WlBuffer,
            wl_compositor::{WlCompositor, WlCompositorHandler},
            wl_output::{WlOutput, WlOutputTransform},
            wl_surface::{WlSurface, WlSurfaceHandler},
        },
        xdg_decoration_unstable_v1::{
            zxdg_decoration_manager_v1::{ZxdgDecorationManagerV1, ZxdgDecorationManagerV1Handler},
            zxdg_toplevel_decoration_v1::{
                ZxdgToplevelDecorationV1, ZxdgToplevelDecorationV1Handler,
                ZxdgToplevelDecorationV1Mode,
            },
        },
        xdg_shell::{
            xdg_popup::XdgPopup,
            xdg_positioner::{XdgPositioner, XdgPositionerHandler},
            xdg_surface::{XdgSurface, XdgSurfaceHandler},
            xdg_toplevel::{XdgToplevel, XdgToplevelHandler, XdgToplevelState},
            xdg_wm_base::{XdgWmBase, XdgWmBaseHandler},
        },
    },
};

use crate::{
    client_buffer,
    deco::Deco,
    globals::Globals,
    util::{Bounds, Edges},
};

pub struct ClientWlCompositor;

impl WlCompositorHandler for ClientWlCompositor {
    fn handle_create_surface(&mut self, slf: &Rc<WlCompositor>, id: &Rc<WlSurface>) {
        id.set_handler(ClientWlSurface::default());
        slf.send_create_surface(id);
    }
}

#[derive(Default)]
pub struct ClientWlSurface {
    pub xdg_surface: Option<Rc<XdgSurface>>,

    // All of this is buffered next state, we don't reference past state here
    pub transform: Option<WlOutputTransform>,
    pub scale: Option<i32>,
    pub buffer_size: Option<(i32, i32)>,
    pub wp_src_size: Option<(i32, i32)>,
    pub wp_dest_size: Option<(i32, i32)>,
}

impl WlSurfaceHandler for ClientWlSurface {
    fn handle_set_buffer_transform(&mut self, slf: &Rc<WlSurface>, transform: WlOutputTransform) {
        self.transform = Some(transform);
        slf.send_set_buffer_transform(transform);
    }

    fn handle_set_buffer_scale(&mut self, slf: &Rc<WlSurface>, scale: i32) {
        self.scale = Some(scale);
        slf.send_set_buffer_scale(scale);
    }

    fn handle_attach(
        &mut self,
        slf: &Rc<WlSurface>,
        buffer: Option<&Rc<WlBuffer>>,
        x: i32,
        y: i32,
    ) {
        if let Some(buffer) = buffer {
            if let Ok(buf_handler) = buffer.try_get_handler_ref::<client_buffer::ClientWlBuffer>() {
                self.buffer_size = Some((buf_handler.width, buf_handler.height));
            } else {
                log::warn!("surface {slf:?} buffer with unknown size {buffer:?}");
            }
        } else {
            log::debug!("surface {slf:?} buffer cleared");
        }
        slf.send_attach(buffer, x, y);
    }

    fn handle_commit(&mut self, slf: &Rc<WlSurface>) {
        log::debug!("commit {slf:?}");
        let Some(ref xdg_surface) = self.xdg_surface else {
            // probably a cursor
            slf.send_commit();
            return;
        };
        let surf_handler = xdg_surface.get_handler_ref::<ClientXdgSurface>();
        if let Some(deco) = surf_handler.deco.as_ref() {
            if let Some((width, height)) = self.wp_dest_size {
                deco.handle_intrinsic_size(width, height);
            } else if let Some((width, height)) = self.wp_src_size {
                // "If the source rectangle is set and the destination size is not set,
                // [..] the surface size becomes the source rectangle size"
                deco.handle_intrinsic_size(width, height);
            } else if let Some((mut width, mut height)) = self.buffer_size {
                if let Some(transform) = self.transform
                    && (transform == WlOutputTransform::_90
                        || transform == WlOutputTransform::_270
                        || transform == WlOutputTransform::FLIPPED_270
                        || transform == WlOutputTransform::FLIPPED_270)
                {
                    std::mem::swap(&mut width, &mut height);
                }
                if let Some(scale) = self.scale {
                    width /= scale;
                    height /= scale;
                }
                deco.handle_intrinsic_size(width, height);
            }
            if let Err(e) = deco.handle_commit() {
                log::error!("decoration draw failed: {e}");
            }
        }
        slf.send_commit();
    }
}

pub struct ClientWpViewporter;

impl WpViewporterHandler for ClientWpViewporter {
    fn handle_get_viewport(
        &mut self,
        slf: &Rc<WpViewporter>,
        id: &Rc<WpViewport>,
        surface: &Rc<WlSurface>,
    ) {
        id.set_handler(ClientWpViewport {
            surface: surface.clone(),
        });
        slf.send_get_viewport(id, surface);
    }
}

pub struct ClientWpViewport {
    surface: Rc<WlSurface>,
}

impl WpViewportHandler for ClientWpViewport {
    fn handle_destroy(&mut self, slf: &Rc<WpViewport>) {
        let mut surf_handler = self.surface.get_handler_mut::<ClientWlSurface>();
        surf_handler.wp_src_size = None;
        surf_handler.wp_dest_size = None;
        slf.send_destroy();
    }

    fn handle_set_source(
        &mut self,
        slf: &Rc<WpViewport>,
        x: Fixed,
        y: Fixed,
        width: Fixed,
        height: Fixed,
    ) {
        log::debug!(
            "surface {:?} WP src {width}x{height} @ {x},{y}",
            self.surface
        );
        let mut surf_handler = self.surface.get_handler_mut::<ClientWlSurface>();
        surf_handler.wp_src_size = Some((
            width.to_i32_round_towards_nearest(),
            height.to_i32_round_towards_nearest(),
        ));
        slf.send_set_source(x, y, width, height);
    }

    fn handle_set_destination(&mut self, slf: &Rc<WpViewport>, width: i32, height: i32) {
        log::debug!("surface {:?} WP dest {width}x{height}", self.surface);
        let mut surf_handler = self.surface.get_handler_mut::<ClientWlSurface>();
        surf_handler.wp_dest_size = Some((width, height));
        slf.send_set_destination(width, height);
    }
}

pub struct ClientZxdgDecorationManagerV1;

impl ZxdgDecorationManagerV1Handler for ClientZxdgDecorationManagerV1 {
    fn handle_destroy(&mut self, slf: &Rc<ZxdgDecorationManagerV1>) {
        slf.delete_id();
    }

    fn handle_get_toplevel_decoration(
        &mut self,
        _slf: &Rc<ZxdgDecorationManagerV1>,
        id: &Rc<ZxdgToplevelDecorationV1>,
        toplevel: &Rc<XdgToplevel>,
    ) {
        id.set_handler(ClientZxdgToplevelDecorationV1 {
            toplevel: toplevel.clone(),
        });
        // TODO: send_configure here if a force mode is picked
    }
}

pub struct ClientZxdgToplevelDecorationV1 {
    toplevel: Rc<XdgToplevel>,
}

impl ZxdgToplevelDecorationV1Handler for ClientZxdgToplevelDecorationV1 {
    fn handle_destroy(&mut self, slf: &Rc<ZxdgToplevelDecorationV1>) {
        slf.delete_id();
    }

    fn handle_set_mode(
        &mut self,
        slf: &Rc<ZxdgToplevelDecorationV1>,
        mode: ZxdgToplevelDecorationV1Mode,
    ) {
        let toplevel_handler = self.toplevel.get_handler_ref::<ClientXdgToplevel>();
        toplevel_handler
            .deco
            .set_prefers_ssd(mode == ZxdgToplevelDecorationV1Mode::SERVER_SIDE);
        slf.send_configure(mode);
    }

    fn handle_unset_mode(&mut self, slf: &Rc<ZxdgToplevelDecorationV1>) {
        let toplevel_handler = self.toplevel.get_handler_ref::<ClientXdgToplevel>();
        toplevel_handler.deco.set_prefers_ssd(false);
        slf.send_configure(ZxdgToplevelDecorationV1Mode::CLIENT_SIDE);
    }
}

pub struct ClientXdgWmBase {
    pub globals: Rc<Globals>,
}

impl XdgWmBaseHandler for ClientXdgWmBase {
    fn handle_get_xdg_surface(
        &mut self,
        slf: &Rc<XdgWmBase>,
        id: &Rc<XdgSurface>,
        surface: &Rc<WlSurface>,
    ) {
        let mut surf_handler = surface.get_handler_mut::<ClientWlSurface>();
        surf_handler.xdg_surface = Some(id.clone());
        id.set_handler(ClientXdgSurface {
            deco: None,
            globals: self.globals.clone(),
            surface: surface.clone(),
        });
        slf.send_get_xdg_surface(id, surface);
    }

    fn handle_create_positioner(&mut self, slf: &Rc<XdgWmBase>, id: &Rc<XdgPositioner>) {
        id.set_handler(ClientXdgPositioner::new());
        slf.send_create_positioner(id);
    }
}

struct ClientXdgSurface {
    globals: Rc<Globals>,
    surface: Rc<WlSurface>,
    deco: Option<Rc<Deco>>,
}

impl XdgSurfaceHandler for ClientXdgSurface {
    fn handle_get_toplevel(&mut self, slf: &Rc<XdgSurface>, id: &Rc<XdgToplevel>) {
        let deco = match Deco::new(&self.surface, id, &self.globals) {
            Ok(deco) => deco,
            Err(e) => {
                log::error!("failed to create decoration: {e}");
                slf.send_get_toplevel(id);
                return;
            }
        };
        id.set_handler(ClientXdgToplevel::new(&deco));
        self.deco = Some(deco);
        slf.send_get_toplevel(id);
        // To the actual compositor, we're the client, so *it* should hear that we hard-prefer "client" side deco
        if let Some(ref deco_mgr) = self.globals.zxdg_decoration_manager_v1 {
            let deco_obj = deco_mgr.new_send_get_toplevel_decoration(id);
            deco_obj.set_forward_to_client(false);
            deco_obj.send_set_mode(ZxdgToplevelDecorationV1Mode::CLIENT_SIDE);
        }
    }

    fn handle_get_popup(
        &mut self,
        slf: &Rc<XdgSurface>,
        id: &Rc<XdgPopup>,
        parent: Option<&Rc<XdgSurface>>,
        positioner: &Rc<XdgPositioner>,
    ) {
        if let Some(parent) = parent {
            let parent_handler = parent.get_handler_ref::<ClientXdgSurface>();
            //     self.deco.subsurface.send_place_below(&handler.wl_surface); .. welp
            if let Some(ref deco) = parent_handler.deco {
                let mut pos_handler = positioner.get_handler_mut::<ClientXdgPositioner>();
                pos_handler.parent_assigned(positioner, deco);
            } else {
                log::warn!("no parent toplevel decoration for popup");
            }
        } else {
            log::warn!("no parent for popup");
        }
        slf.send_get_popup(id, parent, positioner);
    }

    fn handle_set_window_geometry(
        &mut self,
        slf: &Rc<XdgSurface>,
        mut x: i32,
        mut y: i32,
        mut width: i32,
        mut height: i32,
    ) {
        if let Some(deco) = self.deco.as_ref() {
            (x, y, width, height) = deco.handle_window_geometry(x, y, width, height);
        }
        slf.send_set_window_geometry(x, y, width, height);
    }

    fn handle_ack_configure(&mut self, slf: &Rc<XdgSurface>, serial: u32) {
        slf.send_ack_configure(serial);
    }

    fn handle_configure(&mut self, slf: &Rc<XdgSurface>, serial: u32) {
        slf.send_configure(serial);
    }
}

struct ClientXdgToplevel {
    deco: Rc<Deco>,
}

impl ClientXdgToplevel {
    fn new(deco: &Rc<Deco>) -> ClientXdgToplevel {
        ClientXdgToplevel { deco: deco.clone() }
    }
}

#[derive(PartialEq)]
enum ToplevelState {
    Normal,
    Maximixed,
    Fullscreen,
}

impl XdgToplevelHandler for ClientXdgToplevel {
    fn handle_set_title(&mut self, slf: &Rc<XdgToplevel>, title: &str) {
        slf.send_set_title(title);
    }

    fn handle_set_max_size(&mut self, slf: &Rc<XdgToplevel>, width: i32, height: i32) {
        slf.send_set_max_size(width, height);
    }

    fn handle_set_min_size(&mut self, slf: &Rc<XdgToplevel>, width: i32, height: i32) {
        slf.send_set_min_size(width, height);
    }

    fn handle_set_maximized(&mut self, slf: &Rc<XdgToplevel>) {
        slf.send_set_maximized();
    }

    fn handle_unset_maximized(&mut self, slf: &Rc<XdgToplevel>) {
        slf.send_unset_maximized();
    }

    fn handle_set_fullscreen(&mut self, slf: &Rc<XdgToplevel>, output: Option<&Rc<WlOutput>>) {
        slf.send_set_fullscreen(output);
    }

    fn handle_unset_fullscreen(&mut self, slf: &Rc<XdgToplevel>) {
        slf.send_unset_fullscreen();
    }

    fn handle_configure(&mut self, slf: &Rc<XdgToplevel>, width: i32, height: i32, states: &[u8]) {
        log::debug!("configure {slf:?}: {width}x{height}, {states:?}");
        // SAFETY: The states array comes from the wayland wire format as a
        // sequence of u32 values; alignment is guaranteed by the protocol.
        let (_prefix, states, _suffix) = unsafe { states.align_to::<u32>() };
        let mut restricted_edges = Edges::default();
        let mut top_state = ToplevelState::Normal;
        let mut resizing = false;
        let mut activated = false;
        let mut suspended = false;
        for state in states {
            if *state == XdgToplevelState::RESIZING.0 {
                resizing = true;
            } else if *state == XdgToplevelState::ACTIVATED.0 {
                activated = true;
            } else if *state == XdgToplevelState::SUSPENDED.0 {
                suspended = true;
            } else if *state == XdgToplevelState::MAXIMIZED.0 {
                top_state = ToplevelState::Maximixed;
            } else if *state == XdgToplevelState::FULLSCREEN.0 {
                top_state = ToplevelState::Fullscreen;
            } else if *state == XdgToplevelState::TILED_TOP.0
                || *state == XdgToplevelState::CONSTRAINED_TOP.0
            {
                restricted_edges.top = true;
            } else if *state == XdgToplevelState::TILED_RIGHT.0
                || *state == XdgToplevelState::CONSTRAINED_RIGHT.0
            {
                restricted_edges.right = true;
            } else if *state == XdgToplevelState::TILED_BOTTOM.0
                || *state == XdgToplevelState::CONSTRAINED_BOTTOM.0
            {
                restricted_edges.bottom = true;
            } else if *state == XdgToplevelState::TILED_LEFT.0
                || *state == XdgToplevelState::CONSTRAINED_LEFT.0
            {
                restricted_edges.left = true;
            }

            if *state == XdgToplevelState::MAXIMIZED.0 || *state == XdgToplevelState::FULLSCREEN.0 {
                restricted_edges = Edges {
                    top: true,
                    right: true,
                    bottom: true,
                    left: true,
                }
            }
        }

        let mut outer_state = Vec::with_capacity(8);
        if resizing {
            outer_state.push(XdgToplevelState::RESIZING);
        }
        if activated {
            outer_state.push(XdgToplevelState::ACTIVATED);
        }
        if suspended {
            outer_state.push(XdgToplevelState::SUSPENDED);
        }
        match top_state {
            ToplevelState::Normal => {
                // Let the client think it's tiled, so that it avoids drawing its own deco/shadows
                outer_state.push(XdgToplevelState::TILED_TOP);
                outer_state.push(XdgToplevelState::TILED_RIGHT);
                outer_state.push(XdgToplevelState::TILED_BOTTOM);
                outer_state.push(XdgToplevelState::TILED_LEFT);
            }
            ToplevelState::Maximixed => outer_state.push(XdgToplevelState::MAXIMIZED),
            ToplevelState::Fullscreen => outer_state.push(XdgToplevelState::FULLSCREEN),
        };

        self.deco.set_active(activated);
        self.deco
            .set_fullscreen(top_state == ToplevelState::Fullscreen);
        self.deco.set_restricted_edges(restricted_edges);
        let (width, height) = self.deco.transform_configure(width, height);
        // SAFETY: Converting a Vec<XdgToplevelState> (u32 newtype) back to bytes
        // for the wire format; the states are plain u32 values.
        let (_prefix, states, _suffix) = unsafe { outer_state.align_to::<u8>() };
        slf.send_configure(width, height, states);
    }

    fn handle_configure_bounds(&mut self, slf: &Rc<XdgToplevel>, width: i32, height: i32) {
        slf.send_configure_bounds(width, height);
    }
}

enum PositionerOp {
    SetAnchorRect(Bounds),
    SetParentSize(i32, i32),
}

struct ClientXdgPositioner {
    parent_deco: Option<Rc<Deco>>,
    op_queue: Vec<PositionerOp>,
}

impl ClientXdgPositioner {
    fn new() -> ClientXdgPositioner {
        ClientXdgPositioner {
            parent_deco: None,
            op_queue: Vec::with_capacity(4),
        }
    }

    fn parent_assigned(&mut self, slf: &Rc<XdgPositioner>, deco: &Rc<Deco>) {
        self.parent_deco = Some(deco.clone());
        while let Some(op) = self.op_queue.drain(..).next() {
            match op {
                PositionerOp::SetAnchorRect(bounds) => {
                    let (x, y) = deco.transform_anchor(bounds.x, bounds.y);
                    slf.send_set_anchor_rect(x, y, bounds.width, bounds.height);
                }
                PositionerOp::SetParentSize(mut width, mut height) => {
                    (width, height) = deco.transform_size(width, height);
                    slf.send_set_parent_size(width, height);
                }
            }
        }
    }
}

impl XdgPositionerHandler for ClientXdgPositioner {
    fn handle_set_anchor_rect(
        &mut self,
        slf: &Rc<XdgPositioner>,
        mut x: i32,
        mut y: i32,
        width: i32,
        height: i32,
    ) {
        if let Some(ref deco) = self.parent_deco {
            (x, y) = deco.transform_anchor(x, y);
            slf.send_set_anchor_rect(x, y, width, height);
        } else {
            self.op_queue.push(PositionerOp::SetAnchorRect(Bounds {
                x,
                y,
                width,
                height,
            }));
        }
    }

    fn handle_set_parent_size(
        &mut self,
        slf: &Rc<XdgPositioner>,
        mut parent_width: i32,
        mut parent_height: i32,
    ) {
        if let Some(ref deco) = self.parent_deco {
            (parent_width, parent_height) = deco.transform_size(parent_width, parent_height);
            slf.send_set_parent_size(parent_width, parent_height);
        } else {
            self.op_queue
                .push(PositionerOp::SetParentSize(parent_width, parent_height));
        }
    }
}
