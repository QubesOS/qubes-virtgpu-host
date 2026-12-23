use std::rc::Rc;

use wl_proxy::protocols::wayland::{
    wl_data_device::{WlDataDevice, WlDataDeviceHandler},
    wl_data_device_manager::{WlDataDeviceManager, WlDataDeviceManagerHandler},
    wl_data_source::WlDataSource,
    wl_seat::WlSeat,
    wl_surface::WlSurface,
};

use crate::xdg;

/// Handler for the guest's wl_data_device_manager bind. Only get_data_device
/// is mediated (to size-check DND icon surfaces); everything else forwards
/// by default.
pub struct GuestWlDataDeviceManager;

impl WlDataDeviceManagerHandler for GuestWlDataDeviceManager {
    fn handle_get_data_device(
        &mut self,
        slf: &Rc<WlDataDeviceManager>,
        id: &Rc<WlDataDevice>,
        seat: &Rc<WlSeat>,
    ) {
        id.set_handler(GuestWlDataDevice);
        slf.send_get_data_device(id, seat);
    }
}

struct GuestWlDataDevice;

impl WlDataDeviceHandler for GuestWlDataDevice {
    fn handle_start_drag(
        &mut self,
        slf: &Rc<WlDataDevice>,
        source: Option<&Rc<WlDataSource>>,
        origin: &Rc<WlSurface>,
        icon: Option<&Rc<WlSurface>>,
        serial: u32,
    ) {
        let icon = match icon {
            Some(icon) if xdg::check_cursor_or_icon(icon, xdg::CursorOrIcon::DndIcon) => Some(icon),
            _ => None,
        };
        slf.send_start_drag(source, origin, icon, serial);
    }
}
