use std::{collections::HashMap, mem, rc::Rc};

use wl_proxy::{
    global_mapper::GlobalMapper,
    object::{ConcreteObject, Object, ObjectCoreApi, ObjectRcUtils, ObjectUtils},
    protocols::{
        ObjectInterface,
        linux_dmabuf_v1::zwp_linux_dmabuf_v1::ZwpLinuxDmabufV1,
        single_pixel_buffer_v1::wp_single_pixel_buffer_manager_v1::WpSinglePixelBufferManagerV1,
        tablet_v2::zwp_tablet_manager_v2::ZwpTabletManagerV2,
        viewporter::wp_viewporter::WpViewporter,
        wayland::{
            wl_compositor::WlCompositor,
            wl_data_device_manager::WlDataDeviceManager,
            wl_output::WlOutput,
            wl_registry::{WlRegistry, WlRegistryHandler},
            wl_shm::WlShm,
        },
        xdg_decoration_unstable_v1::zxdg_decoration_manager_v1::ZxdgDecorationManagerV1,
        xdg_shell::xdg_wm_base::XdgWmBase,
    },
};

pub use wl_proxy::protocols::{
    cursor_shape_v1::wp_cursor_shape_manager_v1::WpCursorShapeManagerV1,
    fractional_scale_v1::wp_fractional_scale_manager_v1::WpFractionalScaleManagerV1,
    wayland::{
        wl_callback::{WlCallback, WlCallbackHandler},
        wl_display::WlDisplay,
        wl_display::WlDisplayHandler,
        wl_seat::WlSeat,
        wl_subcompositor::WlSubcompositor,
    },
};

use crate::{
    SecProxyConfig,
    output::{FakeOutputHandler, HostOutputHandler, MonitorPrivacyState},
    seat::ProxyWlSeat,
    xdg,
};

#[allow(dead_code)]
pub struct Globals {
    pub config: SecProxyConfig,
    pub monitor_privacy: Option<Rc<MonitorPrivacyState>>,
    pub wl_display: Rc<WlDisplay>,
    pub wl_compositor: Rc<WlCompositor>,
    pub wl_data_device_manager: Rc<WlDataDeviceManager>,
    pub wl_shm: Rc<WlShm>,
    pub wl_subcompositor: Rc<WlSubcompositor>,
    pub wp_viewporter: Rc<WpViewporter>,
    pub wp_single_pixel_buffer_manager_v1: Option<Rc<WpSinglePixelBufferManagerV1>>,
    pub wp_cursor_shape_manager_v1: Option<Rc<WpCursorShapeManagerV1>>,
    pub wp_fractional_scale_manager_v1: Option<Rc<WpFractionalScaleManagerV1>>,
    pub zxdg_decoration_manager_v1: Option<Rc<ZxdgDecorationManagerV1>>,
    pub xdg_wm_base: Rc<XdgWmBase>,
}

/// Globals the guest may see and bind. Everything else (data device, screencopy,
/// foreign-toplevel, virtual keyboard, layer shell, ...) is withheld: binding it
/// would connect the guest straight to the host compositor.
fn guest_global_allowed(interface: ObjectInterface) -> bool {
    use ObjectInterface::*;
    matches!(
        interface,
        WlCompositor
            | WlDataDeviceManager
            | WlShm
            | WlSubcompositor
            | WlSeat
            | WlOutput
            | XdgWmBase
            | WpViewporter
            | WpSinglePixelBufferManagerV1
            | ZwpLinuxDmabufV1
            | WpFractionalScaleManagerV1
            | WpCursorShapeManagerV1
            | ZwpPointerGesturesV1
            | ZwpTabletManagerV2
    )
}

/// Handler for the client-facing wl_registry: filters globals and sets up
/// per-interface handlers for bound objects.
pub struct ClientWlRegistry {
    globals: Rc<Globals>,
    globals_requested: bool,
    mapper: GlobalMapper,
}

impl ClientWlRegistry {
    pub fn new(globals: &Rc<Globals>) -> Self {
        Self {
            globals: globals.clone(),
            globals_requested: false,
            mapper: GlobalMapper::default(),
        }
    }
}

struct PendingWlRegistry;

impl WlRegistryHandler for PendingWlRegistry {
    fn handle_bind(&mut self, slf: &Rc<WlRegistry>, _name: u32, _id: Rc<dyn Object>) {
        crate::util::fail_closed(slf, 1, "early wl_registry.bind");
    }
}

impl WlRegistryHandler for ClientWlRegistry {
    fn handle_bind(&mut self, slf: &Rc<WlRegistry>, name: u32, id: Rc<dyn Object>) {
        let valid = match self.mapper.advertised_global(name) {
            Some((interface, version)) => {
                interface == id.interface() && id.version() > 0 && id.version() <= version
            }
            None => false,
        };
        if !valid {
            log::warn!(
                "refusing guest bind of {} v{} to global {name}",
                id.interface().name(),
                id.version()
            );
            crate::util::fail_closed(slf, 1, "invalid wl_registry.bind");
            return;
        }
        match id.interface() {
            WlCompositor::INTERFACE => {
                id.downcast::<WlCompositor>()
                    .set_handler(xdg::ClientWlCompositor {
                        monitor_privacy: self.globals.monitor_privacy.clone(),
                    })
            }
            WlOutput::INTERFACE => {
                if let Some(privacy) = &self.globals.monitor_privacy {
                    let output = id.downcast::<WlOutput>();
                    output.set_forward_to_client(false);
                    output.set_forward_to_server(false);
                    output.set_handler(FakeOutputHandler::new(privacy));
                    privacy.add_fake_output(&output);
                    return;
                }
            }
            XdgWmBase::INTERFACE => id
                .downcast::<XdgWmBase>()
                .set_handler(xdg::ClientXdgWmBase {
                    globals: self.globals.clone(),
                }),
            WpViewporter::INTERFACE => id
                .downcast::<WpViewporter>()
                .set_handler(xdg::ClientWpViewporter),
            WpSinglePixelBufferManagerV1::INTERFACE => id
                .downcast::<WpSinglePixelBufferManagerV1>()
                .set_handler(crate::client_buffer::ClientWpSinglePixelBufferManagerV1),
            ZxdgDecorationManagerV1::INTERFACE => {
                id.set_forward_to_server(false);
                id.downcast::<ZxdgDecorationManagerV1>()
                    .set_handler(xdg::ClientZxdgDecorationManagerV1);
                return;
            }
            WlSubcompositor::INTERFACE => id
                .downcast::<WlSubcompositor>()
                .set_handler(xdg::ClientWlSubcompositor),
            WlShm::INTERFACE => id
                .downcast::<WlShm>()
                .set_handler(crate::client_buffer::ClientWlShm),
            WlSeat::INTERFACE => id
                .downcast::<WlSeat>()
                .set_handler(crate::seat::GuestWlSeat),
            WlDataDeviceManager::INTERFACE => id
                .downcast::<WlDataDeviceManager>()
                .set_handler(crate::data_device::GuestWlDataDeviceManager),
            ZwpTabletManagerV2::INTERFACE => id
                .downcast::<ZwpTabletManagerV2>()
                .set_handler(crate::seat::GuestZwpTabletManagerV2),
            ZwpLinuxDmabufV1::INTERFACE => id
                .downcast::<ZwpLinuxDmabufV1>()
                .set_handler(crate::client_buffer::ClientZwpLinuxDmabufV1),
            _ => {}
        }
        self.mapper.forward_bind(slf, name, &id);
    }

    fn handle_global(
        &mut self,
        slf: &Rc<WlRegistry>,
        name: u32,
        interface: ObjectInterface,
        version: u32,
    ) {
        if !self.globals_requested {
            self.globals_requested = true;
            self.mapper
                .add_synthetic_global(slf, ObjectInterface::ZxdgDecorationManagerV1, 1);
            if self.globals.monitor_privacy.is_some() {
                self.mapper.add_synthetic_global(
                    slf,
                    ObjectInterface::WlOutput,
                    WlOutput::XML_VERSION,
                );
            }
        }
        match interface {
            ObjectInterface::WlOutput if self.globals.monitor_privacy.is_some() => {
                self.mapper.ignore_global(name);
            }
            ObjectInterface::ZxdgDecorationManagerV1 => {
                self.mapper.ignore_global(name);
            }
            _ if guest_global_allowed(interface) => {
                self.mapper.forward_global(
                    slf,
                    name,
                    interface,
                    version.min(interface.xml_version()),
                );
            }
            _ => {
                self.mapper.ignore_global(name);
            }
        }
    }

    fn handle_global_remove(&mut self, slf: &Rc<WlRegistry>, name: u32) {
        self.mapper.forward_global_remove(slf, name);
    }
}

struct ProxyWlRegistry {
    wl_display: Rc<WlDisplay>,
}

impl WlRegistryHandler for ProxyWlRegistry {
    fn handle_global(
        &mut self,
        slf: &Rc<WlRegistry>,
        name: u32,
        interface: ObjectInterface,
        version: u32,
    ) {
        let display = &mut *self.wl_display.get_handler_mut::<ClientWlDisplay>();
        macro_rules! bind {
            ($field:ident, $ty:ty, $min:expr) => {{
                let proxy = slf.state().create_object::<$ty>(version.min($min));
                proxy.set_forward_to_client(false);
                slf.send_bind(name, proxy.clone());
                display.$field = Some(proxy);
            }};
        }
        match interface {
            WlOutput::INTERFACE => {
                if let Some(privacy) = &display.monitor_privacy {
                    let proxy = slf
                        .state()
                        .create_object::<WlOutput>(version.min(WlOutput::XML_VERSION));
                    proxy.set_forward_to_client(false);
                    proxy.set_handler(HostOutputHandler::new(privacy, name));
                    slf.send_bind(name, proxy.clone());
                    privacy.add_host_output(name, proxy);
                }
            }
            WlCompositor::INTERFACE => bind!(wl_compositor, WlCompositor, 6),
            WlDataDeviceManager::INTERFACE => bind!(wl_data_device_manager, WlDataDeviceManager, 4),
            WlShm::INTERFACE => bind!(wl_shm, WlShm, 2),
            WlSubcompositor::INTERFACE => bind!(wl_subcompositor, WlSubcompositor, 1),
            WpViewporter::INTERFACE => bind!(wp_viewporter, WpViewporter, 1),
            WpSinglePixelBufferManagerV1::INTERFACE => {
                bind!(
                    wp_single_pixel_buffer_manager_v1,
                    WpSinglePixelBufferManagerV1,
                    1
                )
            }
            WpCursorShapeManagerV1::INTERFACE => {
                bind!(wp_cursor_shape_manager_v1, WpCursorShapeManagerV1, 1)
            }
            WpFractionalScaleManagerV1::INTERFACE => {
                bind!(
                    wp_fractional_scale_manager_v1,
                    WpFractionalScaleManagerV1,
                    1
                )
            }
            ZxdgDecorationManagerV1::INTERFACE => {
                bind!(zxdg_decoration_manager_v1, ZxdgDecorationManagerV1, 2)
            }
            XdgWmBase::INTERFACE => bind!(xdg_wm_base, XdgWmBase, 7),
            WlSeat::INTERFACE => display.handle_new_seat(slf, name, version),
            _ => {}
        }
    }

    fn handle_global_remove(&mut self, _slf: &Rc<WlRegistry>, name: u32) {
        let display = &mut *self.wl_display.get_handler_mut::<ClientWlDisplay>();
        if let Some(privacy) = &display.monitor_privacy
            && let Some(output) = privacy.remove_host_output(name)
        {
            output.unset_handler();
            if output.version() >= WlOutput::MSG__RELEASE__SINCE {
                output.send_release();
            }
        }
        if display.globals.is_none() {
            display.initial_seats.remove(&name);
            return;
        }
        if let Some(seat) = display.seats.remove(&name) {
            seat.unset_handler();
            seat.send_release();
        }
    }
}

/// Handler used for the initial, proxy-created wl_callback.
struct ProxyFirstSyncHandler {
    wl_display: Rc<WlDisplay>,
    wl_registry: Rc<WlRegistry>,
}

impl WlCallbackHandler for ProxyFirstSyncHandler {
    fn handle_done(&mut self, slf: &Rc<WlCallback>, _callback_data: u32) {
        slf.unset_handler();
        let display = &mut *self.wl_display.get_handler_mut::<ClientWlDisplay>();
        macro_rules! expect {
            ($field:ident) => {
                let $field = match display.$field.clone() {
                    Some(f) => f,
                    _ => {
                        log::error!(
                            "Server does not support required global {}",
                            stringify!($field)
                        );
                        crate::util::fail_closed(&self.wl_display, 1, "missing required global");
                        return;
                    }
                };
            };
        }
        expect!(wl_compositor);
        expect!(wl_data_device_manager);
        expect!(wl_shm);
        expect!(wl_subcompositor);
        expect!(wp_viewporter);
        expect!(xdg_wm_base);
        let globals = Rc::new(Globals {
            config: display.config,
            monitor_privacy: display.monitor_privacy.clone(),
            wl_display: self.wl_display.clone(),
            wl_data_device_manager,
            wl_compositor,
            wl_shm,
            wl_subcompositor,
            wp_viewporter,
            wp_single_pixel_buffer_manager_v1: display.wp_single_pixel_buffer_manager_v1.clone(),
            wp_cursor_shape_manager_v1: display.wp_cursor_shape_manager_v1.clone(),
            wp_fractional_scale_manager_v1: display.wp_fractional_scale_manager_v1.clone(),
            zxdg_decoration_manager_v1: display.zxdg_decoration_manager_v1.clone(),
            xdg_wm_base,
        });
        for wl_registry in mem::take(&mut display.pending_client_registries) {
            wl_registry.set_handler(ClientWlRegistry::new(&globals));
        }
        display.globals = Some(globals);
        for (name, version) in mem::take(&mut display.initial_seats) {
            display.handle_new_seat(&self.wl_registry, name, version);
        }
    }
}

pub struct ClientWlDisplay {
    config: SecProxyConfig,
    monitor_privacy: Option<Rc<MonitorPrivacyState>>,
    /// The proxy-created wl_registry object.
    registry: Option<Rc<WlRegistry>>,
    /// Client registries waiting for the initial roundtrip to complete.
    pending_client_registries: Vec<Rc<WlRegistry>>,

    /// The globals object created after our initial roundtrip.
    globals: Option<Rc<Globals>>,
    /// The seats advertised by the server.
    seats: HashMap<u32, Rc<WlSeat>>,
    /// The seats advertised by the server that we haven't yet created a wl_seat object
    /// for because the initial roundtrip has not yet completed.
    initial_seats: HashMap<u32, u32>,

    wl_compositor: Option<Rc<WlCompositor>>,
    wl_data_device_manager: Option<Rc<WlDataDeviceManager>>,
    wl_shm: Option<Rc<WlShm>>,
    wl_subcompositor: Option<Rc<WlSubcompositor>>,
    wp_viewporter: Option<Rc<WpViewporter>>,
    wp_single_pixel_buffer_manager_v1: Option<Rc<WpSinglePixelBufferManagerV1>>,
    wp_cursor_shape_manager_v1: Option<Rc<WpCursorShapeManagerV1>>,
    xdg_wm_base: Option<Rc<XdgWmBase>>,
    wp_fractional_scale_manager_v1: Option<Rc<WpFractionalScaleManagerV1>>,
    zxdg_decoration_manager_v1: Option<Rc<ZxdgDecorationManagerV1>>,
}

impl ClientWlDisplay {
    fn handle_new_seat(&mut self, registry: &Rc<WlRegistry>, name: u32, version: u32) {
        let Some(globals) = &self.globals else {
            self.initial_seats.insert(name, version);
            return;
        };
        let proxy = registry.state().create_object::<WlSeat>(version.min(10));
        proxy.set_forward_to_client(false);
        registry.send_bind(name, proxy.clone());
        proxy.set_handler(ProxyWlSeat {
            wl_seat: proxy.clone(),
            globals: globals.clone(),
            wl_pointer: None,
        });
        self.seats.insert(name, proxy);
    }

    pub fn new(config: SecProxyConfig) -> Self {
        Self {
            config,
            monitor_privacy: config
                .monitor_privacy
                .then(|| Rc::new(MonitorPrivacyState::default())),
            registry: None,
            pending_client_registries: Vec::new(),
            globals: None,
            seats: HashMap::new(),
            initial_seats: HashMap::new(),
            wl_compositor: None,
            wl_data_device_manager: None,
            wl_shm: None,
            wl_subcompositor: None,
            wp_viewporter: None,
            wp_single_pixel_buffer_manager_v1: None,
            wp_cursor_shape_manager_v1: None,
            xdg_wm_base: None,
            wp_fractional_scale_manager_v1: None,
            zxdg_decoration_manager_v1: None,
        }
    }
}

impl WlDisplayHandler for ClientWlDisplay {
    fn handle_get_registry(&mut self, slf: &Rc<WlDisplay>, registry: &Rc<WlRegistry>) {
        if self.registry.is_none() {
            let wl_registry = slf.new_send_get_registry();
            wl_registry.set_handler(ProxyWlRegistry {
                wl_display: slf.clone(),
            });
            let sync = slf.new_send_sync();
            sync.set_handler(ProxyFirstSyncHandler {
                wl_display: slf.clone(),
                wl_registry: wl_registry.clone(),
            });
            self.registry = Some(wl_registry);
        }
        slf.send_get_registry(registry);
        if let Some(globals) = &self.globals {
            registry.set_handler(ClientWlRegistry::new(globals));
        } else {
            registry.set_handler(PendingWlRegistry);
            self.pending_client_registries.push(registry.clone());
        }
    }
}
