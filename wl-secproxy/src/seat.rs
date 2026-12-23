use std::rc::Rc;

use wl_proxy::{
    fixed::Fixed,
    object::{Object, ObjectCoreApi, ObjectUtils},
    protocols::{
        cursor_shape_v1::wp_cursor_shape_device_v1::WpCursorShapeDeviceV1,
        tablet_v2::{
            zwp_tablet_manager_v2::{ZwpTabletManagerV2, ZwpTabletManagerV2Handler},
            zwp_tablet_seat_v2::{ZwpTabletSeatV2, ZwpTabletSeatV2Handler},
            zwp_tablet_tool_v2::{ZwpTabletToolV2, ZwpTabletToolV2Handler},
        },
        wayland::{
            wl_pointer::{WlPointer, WlPointerButtonState, WlPointerHandler},
            wl_seat::{WlSeat, WlSeatCapability, WlSeatHandler},
            wl_surface::WlSurface,
        },
    },
};

use crate::{deco::DecoSurface, globals::Globals, xdg};

#[derive(Clone)]
pub struct ProxyWlSeat {
    pub globals: Rc<Globals>,
    pub wl_seat: Rc<WlSeat>,
    pub wl_pointer: Option<Rc<WlPointer>>,
}

impl ProxyWlSeat {
    fn handle_capabilities(&mut self, capabilities: WlSeatCapability) {
        if capabilities.contains(WlSeatCapability::POINTER) {
            if self.wl_pointer.is_none() {
                let wl_pointer = self.wl_seat.new_send_get_pointer();
                wl_pointer.set_forward_to_client(false);
                let wp_cursor_shape_device_v1 = self
                    .globals
                    .wp_cursor_shape_manager_v1
                    .as_ref()
                    .map(|m| m.new_send_get_pointer(&wl_pointer));
                wl_pointer.set_handler(ProxyWlPointer {
                    serial: None,
                    seat: self.wl_seat.clone(),
                    wp_cursor_shape_device_v1,
                    surface: Default::default(),
                    last_xy: None,
                });
                self.wl_pointer = Some(wl_pointer);
            }
        } else {
            if let Some(wl_pointer) = self.wl_pointer.take() {
                let h = &mut *wl_pointer.get_handler_mut::<ProxyWlPointer>();
                if let Some(dev) = &h.wp_cursor_shape_device_v1 {
                    dev.send_destroy();
                }
                wl_pointer.unset_handler();
                wl_pointer.send_release();
            }
        }
    }
}

impl WlSeatHandler for ProxyWlSeat {
    fn handle_capabilities(&mut self, _slf: &Rc<WlSeat>, capabilities: WlSeatCapability) {
        self.handle_capabilities(capabilities);
    }
}

struct ProxyWlPointer {
    serial: Option<u32>,
    seat: Rc<WlSeat>,
    wp_cursor_shape_device_v1: Option<Rc<WpCursorShapeDeviceV1>>,
    surface: Option<Rc<WlSurface>>,
    last_xy: Option<(Fixed, Fixed)>,
}

impl WlPointerHandler for ProxyWlPointer {
    fn handle_enter(
        &mut self,
        _slf: &Rc<WlPointer>,
        serial: u32,
        surface: &Rc<WlSurface>,
        surface_x: Fixed,
        surface_y: Fixed,
    ) {
        self.surface = Some(surface.clone());
        self.serial = Some(serial);
        self.last_xy = Some((surface_x, surface_y));
        if let Ok(deco) = surface.try_get_handler_mut::<DecoSurface>() {
            deco.pointer_motion(
                serial,
                surface_x,
                surface_y,
                self.wp_cursor_shape_device_v1.as_ref(),
            );
        }
    }

    fn handle_leave(&mut self, _slf: &Rc<WlPointer>, _serial: u32, _surface: &Rc<WlSurface>) {
        self.surface = None;
    }

    fn handle_motion(
        &mut self,
        _slf: &Rc<WlPointer>,
        _time: u32,
        surface_x: Fixed,
        surface_y: Fixed,
    ) {
        let Some(ref surface) = self.surface else {
            return;
        };
        self.last_xy = Some((surface_x, surface_y));
        if let Ok(deco) = surface.try_get_handler_mut::<DecoSurface>()
            && let Some(serial) = self.serial
        {
            deco.pointer_motion(
                serial,
                surface_x,
                surface_y,
                self.wp_cursor_shape_device_v1.as_ref(),
            );
        }
    }

    fn handle_button(
        &mut self,
        _slf: &Rc<WlPointer>,
        serial: u32,
        _time: u32,
        button: u32,
        state: WlPointerButtonState,
    ) {
        let Some(ref surface) = self.surface else {
            return;
        };
        let Some((surface_x, surface_y)) = self.last_xy else {
            return;
        };
        log::debug!("pointer button at {surface_x},{surface_y} on {surface:?}");
        if let Ok(deco) = surface.try_get_handler_mut::<DecoSurface>() {
            deco.pointer_button(&self.seat, serial, surface_x, surface_y, button, state);
        }
    }
}

/// Handler for the guest's own wl_seat bind. Only get_pointer is mediated
/// (to size-check cursor surfaces); everything else forwards by default.
pub struct GuestWlSeat;

impl WlSeatHandler for GuestWlSeat {
    fn handle_get_pointer(&mut self, slf: &Rc<WlSeat>, id: &Rc<WlPointer>) {
        id.set_handler(GuestWlPointer);
        slf.send_get_pointer(id);
    }
}

struct GuestWlPointer;

impl WlPointerHandler for GuestWlPointer {
    fn handle_set_cursor(
        &mut self,
        slf: &Rc<WlPointer>,
        serial: u32,
        surface: Option<&Rc<WlSurface>>,
        hotspot_x: i32,
        hotspot_y: i32,
    ) {
        if let Some(surface) = surface
            && !xdg::check_cursor_or_icon(surface, xdg::CursorOrIcon::Cursor)
        {
            return;
        }
        let (hotspot_x, hotspot_y) = match surface {
            Some(surface) => xdg::clamp_cursor_hotspot(surface, hotspot_x, hotspot_y),
            None => (hotspot_x, hotspot_y),
        };
        slf.send_set_cursor(serial, surface, hotspot_x, hotspot_y);
    }
}

/// Handler for the guest's own zwp_tablet_manager_v2 bind. Only get_tablet_seat
/// is mediated (to reach the tool objects); everything else forwards by default.
pub struct GuestZwpTabletManagerV2;

impl ZwpTabletManagerV2Handler for GuestZwpTabletManagerV2 {
    fn handle_get_tablet_seat(
        &mut self,
        slf: &Rc<ZwpTabletManagerV2>,
        tablet_seat: &Rc<ZwpTabletSeatV2>,
        seat: &Rc<WlSeat>,
    ) {
        tablet_seat.set_handler(GuestZwpTabletSeatV2);
        slf.send_get_tablet_seat(tablet_seat, seat);
    }
}

struct GuestZwpTabletSeatV2;

impl ZwpTabletSeatV2Handler for GuestZwpTabletSeatV2 {
    fn handle_tool_added(&mut self, slf: &Rc<ZwpTabletSeatV2>, id: &Rc<ZwpTabletToolV2>) {
        id.set_handler(GuestZwpTabletToolV2);
        slf.send_tool_added(id);
    }
}

struct GuestZwpTabletToolV2;

impl ZwpTabletToolV2Handler for GuestZwpTabletToolV2 {
    fn handle_set_cursor(
        &mut self,
        slf: &Rc<ZwpTabletToolV2>,
        serial: u32,
        surface: Option<&Rc<WlSurface>>,
        hotspot_x: i32,
        hotspot_y: i32,
    ) {
        if let Some(surface) = surface
            && !xdg::check_cursor_or_icon(surface, xdg::CursorOrIcon::Cursor)
        {
            return;
        }
        let (hotspot_x, hotspot_y) = match surface {
            Some(surface) => xdg::clamp_cursor_hotspot(surface, hotspot_x, hotspot_y),
            None => (hotspot_x, hotspot_y),
        };
        slf.send_set_cursor(serial, surface, hotspot_x, hotspot_y);
    }
}
