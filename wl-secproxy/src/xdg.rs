use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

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
            wl_subcompositor::{WlSubcompositor, WlSubcompositorHandler},
            wl_subsurface::{WlSubsurface, WlSubsurfaceHandler},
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
            xdg_popup::{XdgPopup, XdgPopupHandler},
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
    output::MonitorPrivacyState,
    util::{
        self, Bounds, CLAMP_MARGIN, Edges, MAX_CURSOR_DIM, MAX_DND_ICON_DIM, MAX_SURFACE_DIM,
        MAX_UNION_DIM,
    },
};

pub struct ClientWlCompositor {
    pub monitor_privacy: Option<Rc<MonitorPrivacyState>>,
}

impl WlCompositorHandler for ClientWlCompositor {
    fn handle_create_surface(&mut self, slf: &Rc<WlCompositor>, id: &Rc<WlSurface>) {
        id.set_handler(ClientWlSurface {
            monitor_privacy: self.monitor_privacy.clone(),
            ..Default::default()
        });
        slf.send_create_surface(id);
        if let Some(privacy) = &self.monitor_privacy {
            id.set_forward_to_client(false);
            privacy.add_surface(id);
        }
    }
}

/// Role of a surface used as a cursor or DND icon, with its size limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorOrIcon {
    Cursor,
    DndIcon,
}

impl CursorOrIcon {
    fn max_dim(self) -> i32 {
        match self {
            Self::Cursor => MAX_CURSOR_DIM,
            Self::DndIcon => MAX_DND_ICON_DIM,
        }
    }
}

#[derive(Default)]
pub struct ClientWlSurface {
    pub monitor_privacy: Option<Rc<MonitorPrivacyState>>,
    pub xdg_surface: Option<Rc<XdgSurface>>,
    pub parent: Option<Rc<WlSurface>>,
    pub children: RefCell<Vec<Rc<WlSurface>>>,
    pub pos: Cell<(i32, i32)>,
    pub subsurface: RefCell<Option<Rc<WlSubsurface>>>,
    pub pending_old_rect: RefCell<Option<Bounds>>,
    pub cursor_or_icon: Cell<Option<CursorOrIcon>>,

    // All of this is buffered next state, we don't reference past state here
    pub transform: Option<WlOutputTransform>,
    pub scale: Option<i32>,
    pub buffer_size: Option<(i32, i32)>,
    pub wp_src_size: Option<(i32, i32)>,
    pub wp_dest_size: Option<(i32, i32)>,
}

impl ClientWlSurface {
    fn effective_size(&self) -> Option<(i32, i32)> {
        if let Some((w, h)) = self.wp_dest_size {
            return Some((w.clamp(0, MAX_SURFACE_DIM), h.clamp(0, MAX_SURFACE_DIM)));
        }
        if let Some((w, h)) = self.wp_src_size {
            return Some((w.clamp(0, MAX_SURFACE_DIM), h.clamp(0, MAX_SURFACE_DIM)));
        }
        let (w, h) = self.buffer_display_size()?;
        Some((w.clamp(0, MAX_SURFACE_DIM), h.clamp(0, MAX_SURFACE_DIM)))
    }

    /// Display size derived from the attached buffer, before clamping.
    /// None when a viewport overrides the size (viewport sizes are clamped
    /// both when tracked and when forwarded) or no buffer is attached.
    fn buffer_display_size(&self) -> Option<(i32, i32)> {
        if self.wp_dest_size.is_some() || self.wp_src_size.is_some() {
            return None;
        }
        let (mut width, mut height) = self.buffer_size?;
        if let Some(transform) = self.transform
            && (transform == WlOutputTransform::_90
                || transform == WlOutputTransform::_270
                || transform == WlOutputTransform::FLIPPED_90
                || transform == WlOutputTransform::FLIPPED_270)
        {
            std::mem::swap(&mut width, &mut height);
        }
        if let Some(scale) = self.scale
            && scale > 0
        {
            width /= scale;
            height /= scale;
        }
        Some((width, height))
    }

    fn exceeds_dim(&self, limit: i32) -> bool {
        matches!(self.effective_size(), Some((w, h)) if w > limit || h > limit)
    }
}

/// Marks a surface the guest wants to use as a cursor or DND icon so its
/// commits stay size-checked. Returns false when the surface is untracked,
/// has subsurfaces or another role, or exceeds the role's size limit;
/// callers swallow the request in that case.
pub fn check_cursor_or_icon(surface: &Rc<WlSurface>, role: CursorOrIcon) -> bool {
    let Ok(h) = surface.try_get_handler_ref::<ClientWlSurface>() else {
        log::warn!("refusing {role:?} role for untracked surface {surface:?}");
        return false;
    };
    if h.parent.is_some() || !h.children.borrow().is_empty() || h.xdg_surface.is_some() {
        log::debug!("refusing {role:?} role for surface {surface:?} that already has a role");
        return false;
    }
    if h.exceeds_dim(role.max_dim()) {
        log::debug!("refusing {role:?} surface {surface:?}: too large");
        return false;
    }
    h.cursor_or_icon.set(Some(role));
    true
}

pub fn clamp_cursor_hotspot(surface: &Rc<WlSurface>, x: i32, y: i32) -> (i32, i32) {
    let size = surface
        .try_get_handler_ref::<ClientWlSurface>()
        .ok()
        .and_then(|h| h.effective_size());
    let (w, h) = size.unwrap_or((MAX_CURSOR_DIM, MAX_CURSOR_DIM));
    (x.clamp(0, w), y.clamp(0, h))
}

fn is_cursor_or_icon(surface: &Rc<WlSurface>) -> bool {
    surface
        .try_get_handler_ref::<ClientWlSurface>()
        .is_ok_and(|h| h.cursor_or_icon.get().is_some())
}

impl WlSurfaceHandler for ClientWlSurface {
    fn handle_destroy(&mut self, slf: &Rc<WlSurface>) {
        if let Some(privacy) = &self.monitor_privacy {
            privacy.remove_surface(slf);
        }
        if let Some(xdg_surface) = self.xdg_surface.take()
            && let Ok(mut h) = xdg_surface.try_get_handler_mut::<ClientXdgSurface>()
        {
            if let Some(deco) = h.deco.take() {
                deco.destroy();
            }
            if let Some(ext) = h.ext_deco.take() {
                ext.destroy();
            }
        }
        if let Some(parent) = self.parent.take() {
            if let Ok(h) = parent.try_get_handler_mut::<ClientWlSurface>() {
                h.children.borrow_mut().retain(|s| !Rc::ptr_eq(s, slf));
            }
            *self.subsurface.borrow_mut() = None;
        }
        // The spec unmaps subsurfaces whose parent is destroyed; detach them
        // from the dead tree so no links pin it alive.
        for child in self.children.borrow().iter() {
            if let Ok(mut h) = child.try_get_handler_mut::<ClientWlSurface>() {
                h.parent = None;
            }
        }
        self.children.borrow_mut().clear();
        slf.send_destroy();
    }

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
        _x: i32,
        _y: i32,
    ) {
        if let Some(buffer) = buffer {
            if let Ok(buf_handler) = buffer.try_get_handler_ref::<client_buffer::ClientWlBuffer>() {
                self.buffer_size = Some((buf_handler.width, buf_handler.height));
            } else {
                // wl_surface.error.invalid_size
                util::fail_closed(slf, 2, "buffer with unknown size");
                return;
            }
        } else {
            log::debug!("surface {slf:?} buffer cleared");
            self.buffer_size = None;
        }
        // XXX: this offset (and below) is odd. teleport for toplevels, no-op for subsurf/xdg-popup. investigate if something breaks..
        slf.send_attach(buffer, 0, 0);
    }

    fn handle_offset(&mut self, slf: &Rc<WlSurface>, x: i32, y: i32) {
        log::debug!("surface {slf:?} offset({x},{y}) swallowed");
    }

    fn handle_commit(&mut self, slf: &Rc<WlSurface>) {
        log::debug!("commit {slf:?}");
        if let Some(role) = self.cursor_or_icon.get()
            && self.exceeds_dim(role.max_dim())
        {
            log::debug!("commit {slf:?} swallowed: {role:?} surface too large");
            return;
        }
        if !refresh_deco(slf, self) {
            return;
        }
        slf.send_commit();
        for child in self.children.borrow().iter() {
            if let Ok(h) = child.try_get_handler_ref::<ClientWlSurface>() {
                h.pending_old_rect.borrow_mut().take();
            }
        }
    }
}

#[derive(Clone)]
struct SurfData {
    pos: (i32, i32),
    size: Option<(i32, i32)>,
    parent: Option<Rc<WlSurface>>,
    xdg_surface: Option<Rc<XdgSurface>>,
}

fn surf_data(h: &ClientWlSurface) -> SurfData {
    SurfData {
        pos: h.pos.get(),
        size: h.effective_size(),
        parent: h.parent.clone(),
        xdg_surface: h.xdg_surface.clone(),
    }
}

/// Handler data for `surf`, using `start_h` when `surf` is `start` (its
/// handler is already borrowed by the caller).
fn data_of(
    surf: &Rc<WlSurface>,
    start: &Rc<WlSurface>,
    start_h: &ClientWlSurface,
) -> Option<SurfData> {
    if Rc::ptr_eq(surf, start) {
        Some(surf_data(start_h))
    } else {
        surf.try_get_handler_ref::<ClientWlSurface>()
            .ok()
            .map(|h| surf_data(&h))
    }
}

fn tree_root(
    start: &Rc<WlSurface>,
    start_h: &ClientWlSurface,
) -> Option<(Rc<WlSurface>, SurfData)> {
    let mut cur = start.clone();
    let mut data = data_of(&cur, start, start_h)?;
    while let Some(parent) = data.parent.clone() {
        cur = parent;
        data = data_of(&cur, start, start_h)?;
    }
    Some((cur, data))
}

fn rect_union(a: Bounds, b: Bounds) -> Bounds {
    let x0 = a.x.min(b.x);
    let y0 = a.y.min(b.y);
    let x1 = a.x.saturating_add(a.width).max(b.x.saturating_add(b.width));
    let y1 =
        a.y.saturating_add(a.height)
            .max(b.y.saturating_add(b.height));
    Bounds {
        x: x0,
        y: y0,
        width: x1.saturating_sub(x0),
        height: y1.saturating_sub(y0),
    }
}

fn sat_i32(v: i64) -> i32 {
    v.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

fn add_rect(bbox: &mut Option<Bounds>, r: Bounds) {
    *bbox = Some(match bbox.take() {
        None => r,
        Some(cur) => rect_union(cur, r),
    });
}

fn cap_bounds(b: Bounds) -> Bounds {
    Bounds {
        x: b.x,
        y: b.y,
        width: b.width.min(MAX_UNION_DIM),
        height: b.height.min(MAX_UNION_DIM),
    }
}

fn clamp_abs(abs: i64, main: i64, sub: i64, m: i64) -> i64 {
    let hi_full = main + m - sub;
    if -m <= hi_full {
        abs.clamp(-m, hi_full)
    } else {
        abs.clamp(-m, main + m)
    }
}

#[allow(clippy::too_many_arguments)]
fn reclamp_child(
    ch: &ClientWlSurface,
    child: &Rc<WlSurface>,
    origin: (i64, i64),
    main: Option<(i32, i32)>,
    m: i64,
    bbox: &mut Option<Bounds>,
    stack: &mut Vec<(Rc<WlSurface>, (i64, i64))>,
) {
    let cpos = ch.pos.get();
    let abs = (origin.0 + i64::from(cpos.0), origin.1 + i64::from(cpos.1));
    let size = ch.effective_size().unwrap_or((0, 0));
    let mut clamped = abs;
    if let Some((mw, mh)) = main {
        clamped = (
            clamp_abs(abs.0, i64::from(mw), i64::from(size.0.max(0)), m),
            clamp_abs(abs.1, i64::from(mh), i64::from(size.1.max(0)), m),
        );
    }
    if clamped != abs {
        let old = Bounds {
            x: sat_i32(abs.0),
            y: sat_i32(abs.1),
            width: size.0,
            height: size.1,
        };
        let newpos = (sat_i32(clamped.0 - origin.0), sat_i32(clamped.1 - origin.1));
        if let Some(sub) = &*ch.subsurface.borrow() {
            let _ = sub.try_send_set_position(newpos.0, newpos.1);
        }
        ch.pos.set(newpos);
        *ch.pending_old_rect.borrow_mut() = Some(old);
        add_rect(bbox, old);
    }
    stack.push((child.clone(), clamped));
}

#[allow(clippy::too_many_arguments)]
fn reclamp_node(
    h: &ClientWlSurface,
    origin: (i64, i64),
    main: Option<(i32, i32)>,
    m: i64,
    bbox: &mut Option<Bounds>,
    stack: &mut Vec<(Rc<WlSurface>, (i64, i64))>,
    start: &Rc<WlSurface>,
    start_h: &ClientWlSurface,
) -> bool {
    if let Some((w, hh)) = h.buffer_display_size()
        && (w > MAX_SURFACE_DIM || hh > MAX_SURFACE_DIM)
    {
        // wl_surface.error.invalid_size
        util::fail_closed(start, 2, "surface buffer exceeds maximum size");
        return false;
    }
    if let Some((w, hh)) = h.effective_size() {
        add_rect(
            bbox,
            Bounds {
                x: sat_i32(origin.0),
                y: sat_i32(origin.1),
                width: w,
                height: hh,
            },
        );
    }
    if let Some(old) = *h.pending_old_rect.borrow() {
        add_rect(bbox, old);
    }
    for child in h.children.borrow().iter() {
        if Rc::ptr_eq(child, start) {
            reclamp_child(start_h, child, origin, main, m, bbox, stack);
        } else if let Ok(ch) = child.try_get_handler_ref::<ClientWlSurface>() {
            reclamp_child(&ch, child, origin, main, m, bbox, stack);
        }
    }
    true
}

/// Walks the tree, re-clamping every subsurface to the `CLAMP_MARGIN`
/// region around the main surface and sending corrective set_position
/// requests for the ones that drifted out (main resize, ancestor moves).
/// Returns the union of the clamped tree and the pre-correction rects, so
/// the decoration covers both until the corrections apply at the parent
/// commit that clears them. Sets `violated` and returns None when any
/// surface's buffer-derived display size exceeds `MAX_SURFACE_DIM`.
fn reclamp_tree(
    root: &Rc<WlSurface>,
    root_data: &SurfData,
    start: &Rc<WlSurface>,
    start_h: &ClientWlSurface,
    violated: &mut bool,
) -> Option<Bounds> {
    let m = i64::from(CLAMP_MARGIN);
    let main = root_data.size.filter(|(w, h)| *w > 0 && *h > 0);
    let mut bbox: Option<Bounds> = None;
    let mut stack: Vec<(Rc<WlSurface>, (i64, i64))> = vec![(root.clone(), (0, 0))];
    while let Some((surf, origin)) = stack.pop() {
        let ok = if Rc::ptr_eq(&surf, start) {
            reclamp_node(
                start_h, origin, main, m, &mut bbox, &mut stack, start, start_h,
            )
        } else if let Ok(h) = surf.try_get_handler_ref::<ClientWlSurface>() {
            reclamp_node(&h, origin, main, m, &mut bbox, &mut stack, start, start_h)
        } else {
            true
        };
        if !ok {
            *violated = true;
            return None;
        }
    }
    bbox
}

fn commit_deco(root: &Rc<WlSurface>, deco: &Rc<Deco>, bounds: Bounds) -> bool {
    deco.set_union_bounds(cap_bounds(bounds));
    if let Err(e) = deco.handle_commit() {
        log::error!("decoration draw failed: {e}");
        util::fail_closed(root, 1, "decoration draw failed");
        return false;
    }
    true
}

fn deco_update(
    root: &Rc<WlSurface>,
    root_data: &SurfData,
    start: &Rc<WlSurface>,
    start_h: &ClientWlSurface,
    deco: &Rc<Deco>,
) -> bool {
    let mut violated = false;
    let Some(bounds) = reclamp_tree(root, root_data, start, start_h, &mut violated) else {
        return !violated;
    };
    commit_deco(root, deco, bounds)
}

/// Recomputes the union bounds of the tree containing `start` and redraws
/// its decoration, if any. Called before forwarding every surface commit so
/// the decoration always covers the content the commit is about to show.
/// Returns false when the proxy was torn down and the commit must not be
/// forwarded.
fn refresh_deco(start: &Rc<WlSurface>, start_h: &ClientWlSurface) -> bool {
    let Some((root, root_data)) = tree_root(start, start_h) else {
        return true;
    };
    let Some(xdg_surface) = root_data.xdg_surface.clone() else {
        return true;
    };
    let Ok(mut xdg_h) = xdg_surface.try_get_handler_mut::<ClientXdgSurface>() else {
        return true;
    };
    if let Some(deco) = xdg_h.deco.clone() {
        drop(xdg_h);
        return deco_update(&root, &root_data, start, start_h, &deco);
    }
    ext_update(&mut xdg_h, &root, &root_data, start, start_h)
}

/// Clamps a subsurface position so the subsurface stays within
/// `CLAMP_MARGIN` of the main surface when it fits, sliding it back
/// inside otherwise.
fn clamp_position(parent: &Rc<WlSurface>, surface: &Rc<WlSurface>, x: i32, y: i32) -> (i32, i32) {
    let mut origin = (0i64, 0i64);
    let mut cur = parent.clone();
    let main_size = loop {
        let data = {
            let Ok(h) = cur.try_get_handler_ref::<ClientWlSurface>() else {
                return (x, y);
            };
            surf_data(&h)
        };
        match data.parent {
            None => break data.size,
            Some(p) => {
                origin.0 += i64::from(data.pos.0);
                origin.1 += i64::from(data.pos.1);
                cur = p;
            }
        }
    };
    let Some((mw, mh)) = main_size else {
        return (x, y);
    };
    if mw <= 0 || mh <= 0 {
        return (x, y);
    }
    let (sw, sh) = surface
        .try_get_handler_ref::<ClientWlSurface>()
        .ok()
        .and_then(|h| h.effective_size())
        .unwrap_or((0, 0));
    let m = i64::from(CLAMP_MARGIN);
    let clamp_axis = |pos: i32, org: i64, main: i32, sub: i32| -> i32 {
        let abs = clamp_abs(
            org + i64::from(pos),
            i64::from(main),
            i64::from(sub.max(0)),
            m,
        );
        (abs - org).clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
    };
    (
        clamp_axis(x, origin.0, mw, sw),
        clamp_axis(y, origin.1, mh, sh),
    )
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
        if x == Fixed::from_f64_lossy(-1.0)
            && y == Fixed::from_f64_lossy(-1.0)
            && width == Fixed::from_f64_lossy(-1.0)
            && height == Fixed::from_f64_lossy(-1.0)
        {
            surf_handler.wp_src_size = None;
            slf.send_set_source(x, y, width, height);
        } else {
            let max = Fixed::from_i32_saturating(MAX_SURFACE_DIM);
            let (width, height) = (
                width.clamp(Fixed::ZERO, max),
                height.clamp(Fixed::ZERO, max),
            );
            surf_handler.wp_src_size = Some((
                width.to_i32_round_towards_nearest(),
                height.to_i32_round_towards_nearest(),
            ));
            slf.send_set_source(x, y, width, height);
        }
    }

    fn handle_set_destination(&mut self, slf: &Rc<WpViewport>, width: i32, height: i32) {
        log::debug!("surface {:?} WP dest {width}x{height}", self.surface);
        let mut surf_handler = self.surface.get_handler_mut::<ClientWlSurface>();
        if width == -1 && height == -1 {
            surf_handler.wp_dest_size = None;
            slf.send_set_destination(width, height);
        } else {
            let (width, height) = (
                width.clamp(0, MAX_SURFACE_DIM),
                height.clamp(0, MAX_SURFACE_DIM),
            );
            surf_handler.wp_dest_size = Some((width, height));
            slf.send_set_destination(width, height);
        }
    }
}

/// Validates a get_subsurface request per the wl_subcompositor spec, keeping
/// the local parent/children bookkeeping acyclic: the surface must not
/// already have a role (bad_surface) and the parent must not be the surface
/// itself or one of its descendants (bad_parent).
fn check_subsurface_pair(
    surface: &Rc<WlSurface>,
    parent: &Rc<WlSurface>,
) -> Result<(), (u32, &'static str)> {
    let mut cur = parent.clone();
    loop {
        if Rc::ptr_eq(&cur, surface) {
            // wl_subcompositor.error.bad_parent
            return Err((1, "subsurface parent is the surface or its descendant"));
        }
        let next = {
            let Ok(h) = cur.try_get_handler_ref::<ClientWlSurface>() else {
                break;
            };
            h.parent.clone()
        };
        let Some(next) = next else {
            break;
        };
        cur = next;
    }
    if let Ok(h) = surface.try_get_handler_ref::<ClientWlSurface>()
        && (h.subsurface.borrow().is_some() || h.xdg_surface.is_some())
    {
        // wl_subcompositor.error.bad_surface
        return Err((0, "surface already has a role"));
    }
    Ok(())
}

pub struct ClientWlSubcompositor;

impl WlSubcompositorHandler for ClientWlSubcompositor {
    fn handle_get_subsurface(
        &mut self,
        slf: &Rc<WlSubcompositor>,
        id: &Rc<WlSubsurface>,
        surface: &Rc<WlSurface>,
        parent: &Rc<WlSurface>,
    ) {
        if let Err((code, why)) = check_subsurface_pair(surface, parent) {
            util::fail_closed(slf, code, why);
            return;
        }
        if is_cursor_or_icon(surface) || is_cursor_or_icon(parent) {
            log::debug!("get_subsurface swallowed: cursor/icon surface involved");
            id.set_handler(SwallowedWlSubsurface);
            return;
        }
        id.set_handler(ClientWlSubsurface {
            parent: parent.clone(),
            surface: surface.clone(),
        });
        slf.send_get_subsurface(id, surface, parent);
        if let Ok(mut h) = surface.try_get_handler_mut::<ClientWlSurface>() {
            h.parent = Some(parent.clone());
            h.pos.set((0, 0));
            *h.subsurface.borrow_mut() = Some(id.clone());
        }
        if let Ok(parent_h) = parent.try_get_handler_ref::<ClientWlSurface>() {
            parent_h.children.borrow_mut().push(surface.clone());
        }
    }
}

struct ClientWlSubsurface {
    parent: Rc<WlSurface>,
    surface: Rc<WlSurface>,
}

/// Handler for wl_subsurface objects whose get_subsurface was swallowed
/// because a cursor/icon surface was involved; requests are dropped and
/// destroy only releases the client-side id.
struct SwallowedWlSubsurface;

impl WlSubsurfaceHandler for SwallowedWlSubsurface {
    fn handle_destroy(&mut self, slf: &Rc<WlSubsurface>) {
        slf.delete_id();
    }

    fn handle_set_position(&mut self, _slf: &Rc<WlSubsurface>, _x: i32, _y: i32) {}

    fn handle_place_above(&mut self, _slf: &Rc<WlSubsurface>, _sibling: &Rc<WlSurface>) {}

    fn handle_place_below(&mut self, _slf: &Rc<WlSubsurface>, _sibling: &Rc<WlSurface>) {}

    fn handle_set_sync(&mut self, _slf: &Rc<WlSubsurface>) {}

    fn handle_set_desync(&mut self, _slf: &Rc<WlSubsurface>) {}
}

impl WlSubsurfaceHandler for ClientWlSubsurface {
    fn handle_destroy(&mut self, slf: &Rc<WlSubsurface>) {
        if let Ok(parent_h) = self.parent.try_get_handler_ref::<ClientWlSurface>() {
            parent_h
                .children
                .borrow_mut()
                .retain(|s| !Rc::ptr_eq(s, &self.surface));
        }
        if let Ok(mut h) = self.surface.try_get_handler_mut::<ClientWlSurface>() {
            h.parent = None;
            *h.subsurface.borrow_mut() = None;
        }
        slf.send_destroy();
    }

    fn handle_set_position(&mut self, slf: &Rc<WlSubsurface>, x: i32, y: i32) {
        let (x, y) = clamp_position(&self.parent, &self.surface, x, y);
        if let Ok(h) = self.surface.try_get_handler_mut::<ClientWlSurface>() {
            h.pos.set((x, y));
        }
        slf.send_set_position(x, y);
    }

    fn handle_place_above(&mut self, slf: &Rc<WlSubsurface>, sibling: &Rc<WlSurface>) {
        slf.send_place_above(sibling);
    }

    fn handle_place_below(&mut self, slf: &Rc<WlSubsurface>, sibling: &Rc<WlSurface>) {
        slf.send_place_below(sibling);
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
        if let Some(deco) = toplevel_handler.deco.upgrade() {
            deco.set_prefers_ssd(mode == ZxdgToplevelDecorationV1Mode::SERVER_SIDE);
        }
        slf.send_configure(mode);
    }

    fn handle_unset_mode(&mut self, slf: &Rc<ZxdgToplevelDecorationV1>) {
        let toplevel_handler = self.toplevel.get_handler_ref::<ClientXdgToplevel>();
        if let Some(deco) = toplevel_handler.deco.upgrade() {
            deco.set_prefers_ssd(false);
        }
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
        if let Some(old) = surf_handler.xdg_surface.replace(id.clone())
            && let Ok(mut old_h) = old.try_get_handler_mut::<ClientXdgSurface>()
            && let Some(deco) = old_h.deco.take()
        {
            deco.destroy();
        }
        id.set_handler(ClientXdgSurface {
            deco: None,
            globals: self.globals.clone(),
            surface: surface.clone(),
            popup_parent: None,
            host_window_geometry: Cell::new(None),
            popup_window_geometry_origin: Cell::new(None),
            ext_deco: None,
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
    popup_parent: Option<Rc<XdgSurface>>,
    host_window_geometry: Cell<Option<Bounds>>,
    /// Popup's window-geometry origin in root-surface-local coordinates,
    /// set from each xdg_popup.configure.
    popup_window_geometry_origin: Cell<Option<(i32, i32)>>,
    ext_deco: Option<Rc<Deco>>,
}

impl ClientXdgSurface {
    /// Host window-geometry origin in root-surface-local coordinates.
    /// Toplevels default to their surface origin when no geometry was set;
    /// popups report None until their first xdg_popup.configure.
    fn host_window_geometry_origin(&self) -> Option<(i32, i32)> {
        if self.popup_parent.is_some() {
            self.popup_window_geometry_origin.get()
        } else {
            Some(
                self.host_window_geometry
                    .get()
                    .map(|g| (g.x, g.y))
                    .unwrap_or((0, 0)),
            )
        }
    }
}

impl XdgSurfaceHandler for ClientXdgSurface {
    fn handle_destroy(&mut self, slf: &Rc<XdgSurface>) {
        if let Some(deco) = self.deco.take() {
            deco.destroy();
        }
        if let Some(ext) = self.ext_deco.take() {
            ext.destroy();
        }
        if let Ok(mut h) = self.surface.try_get_handler_mut::<ClientWlSurface>()
            && h.xdg_surface.as_ref().is_some_and(|s| Rc::ptr_eq(s, slf))
        {
            h.xdg_surface = None;
        }
        slf.send_destroy();
    }

    fn handle_get_toplevel(&mut self, slf: &Rc<XdgSurface>, id: &Rc<XdgToplevel>) {
        if let Some(old) = self.deco.take() {
            old.destroy();
        }
        if let Some(ext) = self.ext_deco.take() {
            ext.destroy();
        }
        let deco = match Deco::new(&self.surface, Some(id), &self.globals) {
            Ok(deco) => deco,
            Err(e) => {
                log::error!("failed to create decoration: {e}");
                util::fail_closed(slf, 1, "decoration creation failed");
                return;
            }
        };
        id.set_handler(ClientXdgToplevel::new(slf, &deco));
        self.deco = Some(deco.clone());
        slf.send_get_toplevel(id);
        if let Ok(surf_h) = self.surface.try_get_handler_ref::<ClientWlSurface>() {
            let data = surf_data(&surf_h);
            if !deco_update(&self.surface, &data, &self.surface, &surf_h, &deco) {
                return;
            }
        }
        // To the actual compositor, we're the client, so *it* should hear that we hard-prefer "client" side deco
        if let Some(ref deco_mgr) = self.globals.zxdg_decoration_manager_v1 {
            let deco_obj = deco_mgr.new_send_get_toplevel_decoration(id);
            deco_obj.set_forward_to_client(false);
            deco.set_toplevel_decoration(&deco_obj);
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
        let Some(parent) = parent else {
            util::fail_closed(slf, 1, "popup without parent");
            return;
        };
        let (Ok(parent_handler), Ok(mut pos_handler)) = (
            parent.try_get_handler_ref::<ClientXdgSurface>(),
            positioner.try_get_handler_mut::<ClientXdgPositioner>(),
        ) else {
            util::fail_closed(slf, 1, "invalid popup parent or positioner");
            return;
        };
        pos_handler.parent_assigned(positioner, parent_handler.deco.as_ref());
        if let Some(ext) = self.ext_deco.take() {
            ext.destroy();
        }
        self.popup_parent = Some(parent.clone());
        id.set_handler(ClientXdgPopup {
            xdg_surface: slf.clone(),
            parent: parent.clone(),
            parent_deco: parent_handler.deco.as_ref().map(Rc::downgrade),
        });
        slf.send_get_popup(id, Some(parent), positioner);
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
        self.host_window_geometry.set(Some(Bounds {
            x,
            y,
            width,
            height,
        }));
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
    xdg_surface: Rc<XdgSurface>,
    deco: Weak<Deco>,
}

impl ClientXdgToplevel {
    fn new(xdg_surface: &Rc<XdgSurface>, deco: &Rc<Deco>) -> ClientXdgToplevel {
        ClientXdgToplevel {
            xdg_surface: xdg_surface.clone(),
            deco: Rc::downgrade(deco),
        }
    }
}

#[derive(PartialEq)]
enum ToplevelState {
    Normal,
    Maximized,
    Fullscreen,
}

impl XdgToplevelHandler for ClientXdgToplevel {
    fn handle_destroy(&mut self, slf: &Rc<XdgToplevel>) {
        if let Some(deco) = self.deco.upgrade() {
            deco.destroy();
            if let Ok(mut h) = self.xdg_surface.try_get_handler_mut::<ClientXdgSurface>()
                && h.deco.as_ref().is_some_and(|d| Rc::ptr_eq(d, &deco))
            {
                h.deco = None;
            }
        }
        self.deco = Weak::new();
        slf.send_destroy();
    }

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
        slf.send_set_fullscreen(output.filter(|output| output.server_id().is_some()));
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
                top_state = ToplevelState::Maximized;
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
            ToplevelState::Maximized => outer_state.push(XdgToplevelState::MAXIMIZED),
            ToplevelState::Fullscreen => outer_state.push(XdgToplevelState::FULLSCREEN),
        };

        let (width, height) = if let Some(deco) = self.deco.upgrade() {
            deco.set_active(activated);
            deco.set_fullscreen(top_state == ToplevelState::Fullscreen);
            deco.set_restricted_edges(restricted_edges);
            deco.transform_configure(width, height)
        } else {
            (width, height)
        };
        let (width, height) = (
            width.clamp(0, MAX_SURFACE_DIM),
            height.clamp(0, MAX_SURFACE_DIM),
        );
        // SAFETY: Converting a Vec<XdgToplevelState> (u32 newtype) back to bytes
        // for the wire format; the states are plain u32 values.
        let (_prefix, states, _suffix) = unsafe { outer_state.align_to::<u8>() };
        slf.send_configure(width, height, states);
    }

    fn handle_configure_bounds(&mut self, slf: &Rc<XdgToplevel>, width: i32, height: i32) {
        slf.send_configure_bounds(
            width.clamp(0, MAX_SURFACE_DIM),
            height.clamp(0, MAX_SURFACE_DIM),
        );
    }
}

struct ClientXdgPopup {
    xdg_surface: Rc<XdgSurface>,
    parent: Rc<XdgSurface>,
    parent_deco: Option<Weak<Deco>>,
}

impl ClientXdgPopup {
    fn destroy_ext(&mut self) {
        if let Ok(mut h) = self.xdg_surface.try_get_handler_mut::<ClientXdgSurface>() {
            h.popup_parent = None;
            if let Some(ext) = h.ext_deco.take() {
                ext.destroy();
            }
        }
    }
}

impl XdgPopupHandler for ClientXdgPopup {
    fn handle_configure(&mut self, slf: &Rc<XdgPopup>, x: i32, y: i32, width: i32, height: i32) {
        if let Ok(mut own) = self.xdg_surface.try_get_handler_mut::<ClientXdgSurface>() {
            if let Ok(parent_h) = self.parent.try_get_handler_ref::<ClientXdgSurface>()
                && let Some(po) = parent_h.host_window_geometry_origin()
            {
                own.popup_window_geometry_origin
                    .set(Some((po.0.saturating_add(x), po.1.saturating_add(y))));
            }
            let surf = own.surface.clone();
            if let Ok(surf_h) = surf.try_get_handler_ref::<ClientWlSurface>() {
                let data = surf_data(&surf_h);
                ext_update(&mut own, &surf, &data, &surf, &surf_h);
            }
        }
        let (x, y) = match self.parent_deco.as_ref().and_then(Weak::upgrade) {
            Some(deco) => deco.untransform_anchor(x, y),
            None => (x, y),
        };
        slf.send_configure(x, y, width, height);
    }

    fn handle_reposition(
        &mut self,
        slf: &Rc<XdgPopup>,
        positioner: &Rc<XdgPositioner>,
        token: u32,
    ) {
        let deco = self.parent_deco.as_ref().and_then(Weak::upgrade);
        let mut pos_handler = positioner.get_handler_mut::<ClientXdgPositioner>();
        pos_handler.parent_assigned(positioner, deco.as_ref());
        slf.send_reposition(positioner, token);
    }

    fn handle_destroy(&mut self, slf: &Rc<XdgPopup>) {
        self.destroy_ext();
        slf.send_destroy();
    }

    fn handle_popup_done(&mut self, slf: &Rc<XdgPopup>) {
        self.destroy_ext();
        slf.send_popup_done();
    }
}

/// Walks the popup parent chain up to the toplevel xdg_surface,
/// returning its surface, decoration and last host window geometry.
fn find_toplevel(
    xdg_surface: &Rc<XdgSurface>,
) -> Option<(Rc<WlSurface>, Rc<Deco>, Option<Bounds>)> {
    let mut cur = xdg_surface.clone();
    loop {
        let h = cur.try_get_handler_ref::<ClientXdgSurface>().ok()?;
        if let Some(deco) = h.deco.clone() {
            return Some((h.surface.clone(), deco, h.host_window_geometry.get()));
        }
        let parent = h.popup_parent.clone();
        drop(h);
        cur = parent?;
    }
}

fn bounds_contains(outer: Bounds, inner: Bounds) -> bool {
    inner.x >= outer.x
        && inner.y >= outer.y
        && i64::from(inner.x) + i64::from(inner.width)
            <= i64::from(outer.x) + i64::from(outer.width)
        && i64::from(inner.y) + i64::from(inner.height)
            <= i64::from(outer.y) + i64::from(outer.height)
}

/// Updates a popup's extension decoration: a toplevel-relative deco surface
/// stacked below the root toplevel's deco, covering the popup's tree where it
/// extends beyond the toplevel's window geometry. The popup tree union is
/// computed in popup-surface-local coordinates and translated by the popup
/// surface's origin in root-surface-local coordinates, resolved from the
/// placements reported by xdg_popup.configure.
fn ext_update(
    own: &mut ClientXdgSurface,
    root: &Rc<WlSurface>,
    root_data: &SurfData,
    start: &Rc<WlSurface>,
    start_h: &ClientWlSurface,
) -> bool {
    let Some(parent) = own.popup_parent.clone() else {
        return true;
    };
    let Some(surface_local_origin) = own.popup_window_geometry_origin.get() else {
        return true;
    };
    let Some((toplevel_surface, toplevel_deco, toplevel_geo)) = find_toplevel(&parent) else {
        return true;
    };
    let inset = own
        .host_window_geometry
        .get()
        .map(|g| (g.x, g.y))
        .unwrap_or((0, 0));
    let origin = (
        surface_local_origin.0.saturating_sub(inset.0),
        surface_local_origin.1.saturating_sub(inset.1),
    );
    let mut violated = false;
    let union = reclamp_tree(root, root_data, start, start_h, &mut violated);
    if violated {
        return false;
    }
    let Some(union) = union else {
        if let Some(ext) = own.ext_deco.take() {
            ext.destroy();
        }
        return true;
    };
    let bounds = Bounds {
        x: sat_i32(i64::from(union.x) + i64::from(origin.0)),
        y: sat_i32(i64::from(union.y) + i64::from(origin.1)),
        width: union.width,
        height: union.height,
    };
    let extends = match toplevel_geo {
        Some(g) => !bounds_contains(g, bounds),
        None => true,
    };
    if !extends {
        if let Some(ext) = own.ext_deco.take() {
            ext.destroy();
        }
        return true;
    }
    let ext = if let Some(ext) = own.ext_deco.clone() {
        ext
    } else {
        let ext = match Deco::new(&toplevel_surface, None, &own.globals) {
            Ok(ext) => ext,
            Err(e) => {
                log::error!("failed to create decoration: {e}");
                util::fail_closed(root, 1, "decoration creation failed");
                return false;
            }
        };
        ext.restack_below(&toplevel_deco);
        ext.set_active(toplevel_deco.is_active());
        own.ext_deco = Some(ext.clone());
        ext
    };
    commit_deco(root, &ext, bounds)
}

enum PositionerOp {
    SetAnchorRect(Bounds),
    SetParentSize(i32, i32),
}

struct ClientXdgPositioner {
    parent_deco: Option<Rc<Deco>>,
    assigned: bool,
    op_queue: Vec<PositionerOp>,
}

impl ClientXdgPositioner {
    fn new() -> ClientXdgPositioner {
        ClientXdgPositioner {
            parent_deco: None,
            assigned: false,
            op_queue: Vec::with_capacity(4),
        }
    }

    fn parent_assigned(&mut self, slf: &Rc<XdgPositioner>, deco: Option<&Rc<Deco>>) {
        self.assigned = true;
        self.parent_deco = deco.cloned();
        for op in self.op_queue.drain(..) {
            match op {
                PositionerOp::SetAnchorRect(bounds) => {
                    let (x, y) = match deco {
                        Some(d) => d.transform_anchor(bounds.x, bounds.y),
                        None => (bounds.x, bounds.y),
                    };
                    slf.send_set_anchor_rect(x, y, bounds.width, bounds.height);
                }
                PositionerOp::SetParentSize(mut width, mut height) => {
                    if let Some(d) = deco {
                        (width, height) = d.transform_size(width, height);
                    }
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
        if self.assigned {
            if let Some(ref deco) = self.parent_deco {
                (x, y) = deco.transform_anchor(x, y);
            }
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
        if self.assigned {
            if let Some(ref deco) = self.parent_deco {
                (parent_width, parent_height) = deco.transform_size(parent_width, parent_height);
            }
            slf.send_set_parent_size(parent_width, parent_height);
        } else {
            self.op_queue
                .push(PositionerOp::SetParentSize(parent_width, parent_height));
        }
    }
}
