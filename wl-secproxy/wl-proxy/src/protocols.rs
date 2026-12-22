pub mod wayland;
#[cfg(feature = "protocol-cursor_shape_v1")]
pub mod cursor_shape_v1;
#[cfg(feature = "protocol-fractional_scale_v1")]
pub mod fractional_scale_v1;
#[cfg(feature = "protocol-linux_dmabuf_v1")]
pub mod linux_dmabuf_v1;
#[cfg(feature = "protocol-security_context_v1")]
pub mod security_context_v1;
#[cfg(feature = "protocol-tablet_v2")]
pub mod tablet_v2;
#[cfg(feature = "protocol-viewporter")]
pub mod viewporter;
#[cfg(feature = "protocol-xdg_decoration_unstable_v1")]
pub mod xdg_decoration_unstable_v1;
#[cfg(feature = "protocol-xdg_shell")]
pub mod xdg_shell;

#[allow(unused_imports)]
mod all_types {
    pub(super) use super::wayland::wl_buffer::WlBuffer;
    pub(super) use super::wayland::wl_callback::WlCallback;
    pub(super) use super::wayland::wl_compositor::WlCompositor;
    pub(super) use super::wayland::wl_data_device::WlDataDevice;
    pub(super) use super::wayland::wl_data_device::WlDataDeviceError;
    pub(super) use super::wayland::wl_data_device_manager::WlDataDeviceManager;
    pub(super) use super::wayland::wl_data_device_manager::WlDataDeviceManagerDndAction;
    pub(super) use super::wayland::wl_data_offer::WlDataOffer;
    pub(super) use super::wayland::wl_data_offer::WlDataOfferError;
    pub(super) use super::wayland::wl_data_source::WlDataSource;
    pub(super) use super::wayland::wl_data_source::WlDataSourceError;
    pub(super) use super::wayland::wl_display::WlDisplay;
    pub(super) use super::wayland::wl_display::WlDisplayError;
    pub(super) use super::wayland::wl_fixes::WlFixes;
    pub(super) use super::wayland::wl_fixes::WlFixesError;
    pub(super) use super::wayland::wl_keyboard::WlKeyboard;
    pub(super) use super::wayland::wl_keyboard::WlKeyboardKeymapFormat;
    pub(super) use super::wayland::wl_keyboard::WlKeyboardKeyState;
    pub(super) use super::wayland::wl_output::WlOutput;
    pub(super) use super::wayland::wl_output::WlOutputSubpixel;
    pub(super) use super::wayland::wl_output::WlOutputTransform;
    pub(super) use super::wayland::wl_output::WlOutputMode;
    pub(super) use super::wayland::wl_pointer::WlPointer;
    pub(super) use super::wayland::wl_pointer::WlPointerError;
    pub(super) use super::wayland::wl_pointer::WlPointerButtonState;
    pub(super) use super::wayland::wl_pointer::WlPointerAxis;
    pub(super) use super::wayland::wl_pointer::WlPointerAxisSource;
    pub(super) use super::wayland::wl_pointer::WlPointerAxisRelativeDirection;
    pub(super) use super::wayland::wl_region::WlRegion;
    pub(super) use super::wayland::wl_registry::WlRegistry;
    pub(super) use super::wayland::wl_seat::WlSeat;
    pub(super) use super::wayland::wl_seat::WlSeatCapability;
    pub(super) use super::wayland::wl_seat::WlSeatError;
    pub(super) use super::wayland::wl_shell::WlShell;
    pub(super) use super::wayland::wl_shell::WlShellError;
    pub(super) use super::wayland::wl_shell_surface::WlShellSurface;
    pub(super) use super::wayland::wl_shell_surface::WlShellSurfaceResize;
    pub(super) use super::wayland::wl_shell_surface::WlShellSurfaceTransient;
    pub(super) use super::wayland::wl_shell_surface::WlShellSurfaceFullscreenMethod;
    pub(super) use super::wayland::wl_shm::WlShm;
    pub(super) use super::wayland::wl_shm::WlShmError;
    pub(super) use super::wayland::wl_shm::WlShmFormat;
    pub(super) use super::wayland::wl_shm_pool::WlShmPool;
    pub(super) use super::wayland::wl_shm_pool::WlShmPoolError;
    pub(super) use super::wayland::wl_subcompositor::WlSubcompositor;
    pub(super) use super::wayland::wl_subcompositor::WlSubcompositorError;
    pub(super) use super::wayland::wl_subsurface::WlSubsurface;
    pub(super) use super::wayland::wl_subsurface::WlSubsurfaceError;
    pub(super) use super::wayland::wl_surface::WlSurface;
    pub(super) use super::wayland::wl_surface::WlSurfaceError;
    pub(super) use super::wayland::wl_touch::WlTouch;
    #[cfg(feature = "protocol-cursor_shape_v1")]
    pub(super) use super::cursor_shape_v1::wp_cursor_shape_device_v1::WpCursorShapeDeviceV1;
    #[cfg(feature = "protocol-cursor_shape_v1")]
    pub(super) use super::cursor_shape_v1::wp_cursor_shape_device_v1::WpCursorShapeDeviceV1Shape;
    #[cfg(feature = "protocol-cursor_shape_v1")]
    pub(super) use super::cursor_shape_v1::wp_cursor_shape_device_v1::WpCursorShapeDeviceV1Error;
    #[cfg(feature = "protocol-cursor_shape_v1")]
    pub(super) use super::cursor_shape_v1::wp_cursor_shape_manager_v1::WpCursorShapeManagerV1;
    #[cfg(feature = "protocol-fractional_scale_v1")]
    pub(super) use super::fractional_scale_v1::wp_fractional_scale_manager_v1::WpFractionalScaleManagerV1;
    #[cfg(feature = "protocol-fractional_scale_v1")]
    pub(super) use super::fractional_scale_v1::wp_fractional_scale_manager_v1::WpFractionalScaleManagerV1Error;
    #[cfg(feature = "protocol-fractional_scale_v1")]
    pub(super) use super::fractional_scale_v1::wp_fractional_scale_v1::WpFractionalScaleV1;
    #[cfg(feature = "protocol-linux_dmabuf_v1")]
    pub(super) use super::linux_dmabuf_v1::zwp_linux_buffer_params_v1::ZwpLinuxBufferParamsV1;
    #[cfg(feature = "protocol-linux_dmabuf_v1")]
    pub(super) use super::linux_dmabuf_v1::zwp_linux_buffer_params_v1::ZwpLinuxBufferParamsV1Error;
    #[cfg(feature = "protocol-linux_dmabuf_v1")]
    pub(super) use super::linux_dmabuf_v1::zwp_linux_buffer_params_v1::ZwpLinuxBufferParamsV1Flags;
    #[cfg(feature = "protocol-linux_dmabuf_v1")]
    pub(super) use super::linux_dmabuf_v1::zwp_linux_dmabuf_feedback_v1::ZwpLinuxDmabufFeedbackV1;
    #[cfg(feature = "protocol-linux_dmabuf_v1")]
    pub(super) use super::linux_dmabuf_v1::zwp_linux_dmabuf_feedback_v1::ZwpLinuxDmabufFeedbackV1TrancheFlags;
    #[cfg(feature = "protocol-linux_dmabuf_v1")]
    pub(super) use super::linux_dmabuf_v1::zwp_linux_dmabuf_v1::ZwpLinuxDmabufV1;
    #[cfg(feature = "protocol-security_context_v1")]
    pub(super) use super::security_context_v1::wp_security_context_manager_v1::WpSecurityContextManagerV1;
    #[cfg(feature = "protocol-security_context_v1")]
    pub(super) use super::security_context_v1::wp_security_context_manager_v1::WpSecurityContextManagerV1Error;
    #[cfg(feature = "protocol-security_context_v1")]
    pub(super) use super::security_context_v1::wp_security_context_v1::WpSecurityContextV1;
    #[cfg(feature = "protocol-security_context_v1")]
    pub(super) use super::security_context_v1::wp_security_context_v1::WpSecurityContextV1Error;
    #[cfg(feature = "protocol-tablet_v2")]
    pub(super) use super::tablet_v2::zwp_tablet_manager_v2::ZwpTabletManagerV2;
    #[cfg(feature = "protocol-tablet_v2")]
    pub(super) use super::tablet_v2::zwp_tablet_pad_dial_v2::ZwpTabletPadDialV2;
    #[cfg(feature = "protocol-tablet_v2")]
    pub(super) use super::tablet_v2::zwp_tablet_pad_group_v2::ZwpTabletPadGroupV2;
    #[cfg(feature = "protocol-tablet_v2")]
    pub(super) use super::tablet_v2::zwp_tablet_pad_ring_v2::ZwpTabletPadRingV2;
    #[cfg(feature = "protocol-tablet_v2")]
    pub(super) use super::tablet_v2::zwp_tablet_pad_ring_v2::ZwpTabletPadRingV2Source;
    #[cfg(feature = "protocol-tablet_v2")]
    pub(super) use super::tablet_v2::zwp_tablet_pad_strip_v2::ZwpTabletPadStripV2;
    #[cfg(feature = "protocol-tablet_v2")]
    pub(super) use super::tablet_v2::zwp_tablet_pad_strip_v2::ZwpTabletPadStripV2Source;
    #[cfg(feature = "protocol-tablet_v2")]
    pub(super) use super::tablet_v2::zwp_tablet_pad_v2::ZwpTabletPadV2;
    #[cfg(feature = "protocol-tablet_v2")]
    pub(super) use super::tablet_v2::zwp_tablet_pad_v2::ZwpTabletPadV2ButtonState;
    #[cfg(feature = "protocol-tablet_v2")]
    pub(super) use super::tablet_v2::zwp_tablet_seat_v2::ZwpTabletSeatV2;
    #[cfg(feature = "protocol-tablet_v2")]
    pub(super) use super::tablet_v2::zwp_tablet_tool_v2::ZwpTabletToolV2;
    #[cfg(feature = "protocol-tablet_v2")]
    pub(super) use super::tablet_v2::zwp_tablet_tool_v2::ZwpTabletToolV2Type;
    #[cfg(feature = "protocol-tablet_v2")]
    pub(super) use super::tablet_v2::zwp_tablet_tool_v2::ZwpTabletToolV2Capability;
    #[cfg(feature = "protocol-tablet_v2")]
    pub(super) use super::tablet_v2::zwp_tablet_tool_v2::ZwpTabletToolV2ButtonState;
    #[cfg(feature = "protocol-tablet_v2")]
    pub(super) use super::tablet_v2::zwp_tablet_tool_v2::ZwpTabletToolV2Error;
    #[cfg(feature = "protocol-tablet_v2")]
    pub(super) use super::tablet_v2::zwp_tablet_v2::ZwpTabletV2;
    #[cfg(feature = "protocol-tablet_v2")]
    pub(super) use super::tablet_v2::zwp_tablet_v2::ZwpTabletV2Bustype;
    #[cfg(feature = "protocol-viewporter")]
    pub(super) use super::viewporter::wp_viewport::WpViewport;
    #[cfg(feature = "protocol-viewporter")]
    pub(super) use super::viewporter::wp_viewport::WpViewportError;
    #[cfg(feature = "protocol-viewporter")]
    pub(super) use super::viewporter::wp_viewporter::WpViewporter;
    #[cfg(feature = "protocol-viewporter")]
    pub(super) use super::viewporter::wp_viewporter::WpViewporterError;
    #[cfg(feature = "protocol-xdg_decoration_unstable_v1")]
    pub(super) use super::xdg_decoration_unstable_v1::zxdg_decoration_manager_v1::ZxdgDecorationManagerV1;
    #[cfg(feature = "protocol-xdg_decoration_unstable_v1")]
    pub(super) use super::xdg_decoration_unstable_v1::zxdg_toplevel_decoration_v1::ZxdgToplevelDecorationV1;
    #[cfg(feature = "protocol-xdg_decoration_unstable_v1")]
    pub(super) use super::xdg_decoration_unstable_v1::zxdg_toplevel_decoration_v1::ZxdgToplevelDecorationV1Error;
    #[cfg(feature = "protocol-xdg_decoration_unstable_v1")]
    pub(super) use super::xdg_decoration_unstable_v1::zxdg_toplevel_decoration_v1::ZxdgToplevelDecorationV1Mode;
    #[cfg(feature = "protocol-xdg_shell")]
    pub(super) use super::xdg_shell::xdg_popup::XdgPopup;
    #[cfg(feature = "protocol-xdg_shell")]
    pub(super) use super::xdg_shell::xdg_popup::XdgPopupError;
    #[cfg(feature = "protocol-xdg_shell")]
    pub(super) use super::xdg_shell::xdg_positioner::XdgPositioner;
    #[cfg(feature = "protocol-xdg_shell")]
    pub(super) use super::xdg_shell::xdg_positioner::XdgPositionerError;
    #[cfg(feature = "protocol-xdg_shell")]
    pub(super) use super::xdg_shell::xdg_positioner::XdgPositionerAnchor;
    #[cfg(feature = "protocol-xdg_shell")]
    pub(super) use super::xdg_shell::xdg_positioner::XdgPositionerGravity;
    #[cfg(feature = "protocol-xdg_shell")]
    pub(super) use super::xdg_shell::xdg_positioner::XdgPositionerConstraintAdjustment;
    #[cfg(feature = "protocol-xdg_shell")]
    pub(super) use super::xdg_shell::xdg_surface::XdgSurface;
    #[cfg(feature = "protocol-xdg_shell")]
    pub(super) use super::xdg_shell::xdg_surface::XdgSurfaceError;
    #[cfg(feature = "protocol-xdg_shell")]
    pub(super) use super::xdg_shell::xdg_toplevel::XdgToplevel;
    #[cfg(feature = "protocol-xdg_shell")]
    pub(super) use super::xdg_shell::xdg_toplevel::XdgToplevelError;
    #[cfg(feature = "protocol-xdg_shell")]
    pub(super) use super::xdg_shell::xdg_toplevel::XdgToplevelResizeEdge;
    #[cfg(feature = "protocol-xdg_shell")]
    pub(super) use super::xdg_shell::xdg_toplevel::XdgToplevelState;
    #[cfg(feature = "protocol-xdg_shell")]
    pub(super) use super::xdg_shell::xdg_toplevel::XdgToplevelWmCapabilities;
    #[cfg(feature = "protocol-xdg_shell")]
    pub(super) use super::xdg_shell::xdg_wm_base::XdgWmBase;
    #[cfg(feature = "protocol-xdg_shell")]
    pub(super) use super::xdg_shell::xdg_wm_base::XdgWmBaseError;

    use crate::protocol_helpers::prelude::*;

    pub(super) fn create_object_for_interface(state: &Rc<State>, interface: &str, version: u32) -> Result<Rc<dyn Object>, ObjectError> {
        ObjectInterface::from_str(interface)
            .ok_or(ObjectError(ObjectErrorKind::UnsupportedInterface(interface.to_string())))
            .and_then(|i| i.create_object(state, version))
    }

    impl ObjectInterface {
        #[expect(clippy::should_implement_trait)]
        pub fn from_str(interface: &str) -> Option<ObjectInterface> {
            static INTERFACES: phf::Map<&'static str, Option<ObjectInterface>> = phf::phf_map! {
                "wl_buffer" => Some(ObjectInterface::WlBuffer),
                "wl_callback" => Some(ObjectInterface::WlCallback),
                "wl_compositor" => Some(ObjectInterface::WlCompositor),
                "wl_data_device" => Some(ObjectInterface::WlDataDevice),
                "wl_data_device_manager" => Some(ObjectInterface::WlDataDeviceManager),
                "wl_data_offer" => Some(ObjectInterface::WlDataOffer),
                "wl_data_source" => Some(ObjectInterface::WlDataSource),
                "wl_display" => Some(ObjectInterface::WlDisplay),
                "wl_fixes" => Some(ObjectInterface::WlFixes),
                "wl_keyboard" => Some(ObjectInterface::WlKeyboard),
                "wl_output" => Some(ObjectInterface::WlOutput),
                "wl_pointer" => Some(ObjectInterface::WlPointer),
                "wl_region" => Some(ObjectInterface::WlRegion),
                "wl_registry" => Some(ObjectInterface::WlRegistry),
                "wl_seat" => Some(ObjectInterface::WlSeat),
                "wl_shell" => Some(ObjectInterface::WlShell),
                "wl_shell_surface" => Some(ObjectInterface::WlShellSurface),
                "wl_shm" => Some(ObjectInterface::WlShm),
                "wl_shm_pool" => Some(ObjectInterface::WlShmPool),
                "wl_subcompositor" => Some(ObjectInterface::WlSubcompositor),
                "wl_subsurface" => Some(ObjectInterface::WlSubsurface),
                "wl_surface" => Some(ObjectInterface::WlSurface),
                "wl_touch" => Some(ObjectInterface::WlTouch),
                "wp_cursor_shape_device_v1" => {
                    #[cfg(feature = "protocol-cursor_shape_v1")] { Some(ObjectInterface::WpCursorShapeDeviceV1) }
                    #[cfg(not(feature = "protocol-cursor_shape_v1"))] { None }
                },
                "wp_cursor_shape_manager_v1" => {
                    #[cfg(feature = "protocol-cursor_shape_v1")] { Some(ObjectInterface::WpCursorShapeManagerV1) }
                    #[cfg(not(feature = "protocol-cursor_shape_v1"))] { None }
                },
                "wp_fractional_scale_manager_v1" => {
                    #[cfg(feature = "protocol-fractional_scale_v1")] { Some(ObjectInterface::WpFractionalScaleManagerV1) }
                    #[cfg(not(feature = "protocol-fractional_scale_v1"))] { None }
                },
                "wp_fractional_scale_v1" => {
                    #[cfg(feature = "protocol-fractional_scale_v1")] { Some(ObjectInterface::WpFractionalScaleV1) }
                    #[cfg(not(feature = "protocol-fractional_scale_v1"))] { None }
                },
                "zwp_linux_buffer_params_v1" => {
                    #[cfg(feature = "protocol-linux_dmabuf_v1")] { Some(ObjectInterface::ZwpLinuxBufferParamsV1) }
                    #[cfg(not(feature = "protocol-linux_dmabuf_v1"))] { None }
                },
                "zwp_linux_dmabuf_feedback_v1" => {
                    #[cfg(feature = "protocol-linux_dmabuf_v1")] { Some(ObjectInterface::ZwpLinuxDmabufFeedbackV1) }
                    #[cfg(not(feature = "protocol-linux_dmabuf_v1"))] { None }
                },
                "zwp_linux_dmabuf_v1" => {
                    #[cfg(feature = "protocol-linux_dmabuf_v1")] { Some(ObjectInterface::ZwpLinuxDmabufV1) }
                    #[cfg(not(feature = "protocol-linux_dmabuf_v1"))] { None }
                },
                "wp_security_context_manager_v1" => {
                    #[cfg(feature = "protocol-security_context_v1")] { Some(ObjectInterface::WpSecurityContextManagerV1) }
                    #[cfg(not(feature = "protocol-security_context_v1"))] { None }
                },
                "wp_security_context_v1" => {
                    #[cfg(feature = "protocol-security_context_v1")] { Some(ObjectInterface::WpSecurityContextV1) }
                    #[cfg(not(feature = "protocol-security_context_v1"))] { None }
                },
                "zwp_tablet_manager_v2" => {
                    #[cfg(feature = "protocol-tablet_v2")] { Some(ObjectInterface::ZwpTabletManagerV2) }
                    #[cfg(not(feature = "protocol-tablet_v2"))] { None }
                },
                "zwp_tablet_pad_dial_v2" => {
                    #[cfg(feature = "protocol-tablet_v2")] { Some(ObjectInterface::ZwpTabletPadDialV2) }
                    #[cfg(not(feature = "protocol-tablet_v2"))] { None }
                },
                "zwp_tablet_pad_group_v2" => {
                    #[cfg(feature = "protocol-tablet_v2")] { Some(ObjectInterface::ZwpTabletPadGroupV2) }
                    #[cfg(not(feature = "protocol-tablet_v2"))] { None }
                },
                "zwp_tablet_pad_ring_v2" => {
                    #[cfg(feature = "protocol-tablet_v2")] { Some(ObjectInterface::ZwpTabletPadRingV2) }
                    #[cfg(not(feature = "protocol-tablet_v2"))] { None }
                },
                "zwp_tablet_pad_strip_v2" => {
                    #[cfg(feature = "protocol-tablet_v2")] { Some(ObjectInterface::ZwpTabletPadStripV2) }
                    #[cfg(not(feature = "protocol-tablet_v2"))] { None }
                },
                "zwp_tablet_pad_v2" => {
                    #[cfg(feature = "protocol-tablet_v2")] { Some(ObjectInterface::ZwpTabletPadV2) }
                    #[cfg(not(feature = "protocol-tablet_v2"))] { None }
                },
                "zwp_tablet_seat_v2" => {
                    #[cfg(feature = "protocol-tablet_v2")] { Some(ObjectInterface::ZwpTabletSeatV2) }
                    #[cfg(not(feature = "protocol-tablet_v2"))] { None }
                },
                "zwp_tablet_tool_v2" => {
                    #[cfg(feature = "protocol-tablet_v2")] { Some(ObjectInterface::ZwpTabletToolV2) }
                    #[cfg(not(feature = "protocol-tablet_v2"))] { None }
                },
                "zwp_tablet_v2" => {
                    #[cfg(feature = "protocol-tablet_v2")] { Some(ObjectInterface::ZwpTabletV2) }
                    #[cfg(not(feature = "protocol-tablet_v2"))] { None }
                },
                "wp_viewport" => {
                    #[cfg(feature = "protocol-viewporter")] { Some(ObjectInterface::WpViewport) }
                    #[cfg(not(feature = "protocol-viewporter"))] { None }
                },
                "wp_viewporter" => {
                    #[cfg(feature = "protocol-viewporter")] { Some(ObjectInterface::WpViewporter) }
                    #[cfg(not(feature = "protocol-viewporter"))] { None }
                },
                "zxdg_decoration_manager_v1" => {
                    #[cfg(feature = "protocol-xdg_decoration_unstable_v1")] { Some(ObjectInterface::ZxdgDecorationManagerV1) }
                    #[cfg(not(feature = "protocol-xdg_decoration_unstable_v1"))] { None }
                },
                "zxdg_toplevel_decoration_v1" => {
                    #[cfg(feature = "protocol-xdg_decoration_unstable_v1")] { Some(ObjectInterface::ZxdgToplevelDecorationV1) }
                    #[cfg(not(feature = "protocol-xdg_decoration_unstable_v1"))] { None }
                },
                "xdg_popup" => {
                    #[cfg(feature = "protocol-xdg_shell")] { Some(ObjectInterface::XdgPopup) }
                    #[cfg(not(feature = "protocol-xdg_shell"))] { None }
                },
                "xdg_positioner" => {
                    #[cfg(feature = "protocol-xdg_shell")] { Some(ObjectInterface::XdgPositioner) }
                    #[cfg(not(feature = "protocol-xdg_shell"))] { None }
                },
                "xdg_surface" => {
                    #[cfg(feature = "protocol-xdg_shell")] { Some(ObjectInterface::XdgSurface) }
                    #[cfg(not(feature = "protocol-xdg_shell"))] { None }
                },
                "xdg_toplevel" => {
                    #[cfg(feature = "protocol-xdg_shell")] { Some(ObjectInterface::XdgToplevel) }
                    #[cfg(not(feature = "protocol-xdg_shell"))] { None }
                },
                "xdg_wm_base" => {
                    #[cfg(feature = "protocol-xdg_shell")] { Some(ObjectInterface::XdgWmBase) }
                    #[cfg(not(feature = "protocol-xdg_shell"))] { None }
                },
            };
            INTERFACES.get(interface).copied().flatten()
        }

        fn create_object(self, state: &Rc<State>, version: u32) -> Result<Rc<dyn Object>, ObjectError> {
            match self {
                Self::WlBuffer => {
                    if version > WlBuffer::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WlBuffer::new(state, version))
                }
                Self::WlCallback => {
                    if version > WlCallback::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WlCallback::new(state, version))
                }
                Self::WlCompositor => {
                    if version > WlCompositor::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WlCompositor::new(state, version))
                }
                Self::WlDataDevice => {
                    if version > WlDataDevice::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WlDataDevice::new(state, version))
                }
                Self::WlDataDeviceManager => {
                    if version > WlDataDeviceManager::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WlDataDeviceManager::new(state, version))
                }
                Self::WlDataOffer => {
                    if version > WlDataOffer::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WlDataOffer::new(state, version))
                }
                Self::WlDataSource => {
                    if version > WlDataSource::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WlDataSource::new(state, version))
                }
                Self::WlDisplay => {
                    if version > WlDisplay::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WlDisplay::new(state, version))
                }
                Self::WlFixes => {
                    if version > WlFixes::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WlFixes::new(state, version))
                }
                Self::WlKeyboard => {
                    if version > WlKeyboard::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WlKeyboard::new(state, version))
                }
                Self::WlOutput => {
                    if version > WlOutput::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WlOutput::new(state, version))
                }
                Self::WlPointer => {
                    if version > WlPointer::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WlPointer::new(state, version))
                }
                Self::WlRegion => {
                    if version > WlRegion::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WlRegion::new(state, version))
                }
                Self::WlRegistry => {
                    if version > WlRegistry::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WlRegistry::new(state, version))
                }
                Self::WlSeat => {
                    if version > WlSeat::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WlSeat::new(state, version))
                }
                Self::WlShell => {
                    if version > WlShell::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WlShell::new(state, version))
                }
                Self::WlShellSurface => {
                    if version > WlShellSurface::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WlShellSurface::new(state, version))
                }
                Self::WlShm => {
                    if version > WlShm::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WlShm::new(state, version))
                }
                Self::WlShmPool => {
                    if version > WlShmPool::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WlShmPool::new(state, version))
                }
                Self::WlSubcompositor => {
                    if version > WlSubcompositor::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WlSubcompositor::new(state, version))
                }
                Self::WlSubsurface => {
                    if version > WlSubsurface::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WlSubsurface::new(state, version))
                }
                Self::WlSurface => {
                    if version > WlSurface::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WlSurface::new(state, version))
                }
                Self::WlTouch => {
                    if version > WlTouch::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WlTouch::new(state, version))
                }
                #[cfg(feature = "protocol-cursor_shape_v1")]
                Self::WpCursorShapeDeviceV1 => {
                    if version > WpCursorShapeDeviceV1::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WpCursorShapeDeviceV1::new(state, version))
                }
                #[cfg(feature = "protocol-cursor_shape_v1")]
                Self::WpCursorShapeManagerV1 => {
                    if version > WpCursorShapeManagerV1::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WpCursorShapeManagerV1::new(state, version))
                }
                #[cfg(feature = "protocol-fractional_scale_v1")]
                Self::WpFractionalScaleManagerV1 => {
                    if version > WpFractionalScaleManagerV1::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WpFractionalScaleManagerV1::new(state, version))
                }
                #[cfg(feature = "protocol-fractional_scale_v1")]
                Self::WpFractionalScaleV1 => {
                    if version > WpFractionalScaleV1::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WpFractionalScaleV1::new(state, version))
                }
                #[cfg(feature = "protocol-linux_dmabuf_v1")]
                Self::ZwpLinuxBufferParamsV1 => {
                    if version > ZwpLinuxBufferParamsV1::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZwpLinuxBufferParamsV1::new(state, version))
                }
                #[cfg(feature = "protocol-linux_dmabuf_v1")]
                Self::ZwpLinuxDmabufFeedbackV1 => {
                    if version > ZwpLinuxDmabufFeedbackV1::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZwpLinuxDmabufFeedbackV1::new(state, version))
                }
                #[cfg(feature = "protocol-linux_dmabuf_v1")]
                Self::ZwpLinuxDmabufV1 => {
                    if version > ZwpLinuxDmabufV1::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZwpLinuxDmabufV1::new(state, version))
                }
                #[cfg(feature = "protocol-security_context_v1")]
                Self::WpSecurityContextManagerV1 => {
                    if version > WpSecurityContextManagerV1::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WpSecurityContextManagerV1::new(state, version))
                }
                #[cfg(feature = "protocol-security_context_v1")]
                Self::WpSecurityContextV1 => {
                    if version > WpSecurityContextV1::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WpSecurityContextV1::new(state, version))
                }
                #[cfg(feature = "protocol-tablet_v2")]
                Self::ZwpTabletManagerV2 => {
                    if version > ZwpTabletManagerV2::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZwpTabletManagerV2::new(state, version))
                }
                #[cfg(feature = "protocol-tablet_v2")]
                Self::ZwpTabletPadDialV2 => {
                    if version > ZwpTabletPadDialV2::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZwpTabletPadDialV2::new(state, version))
                }
                #[cfg(feature = "protocol-tablet_v2")]
                Self::ZwpTabletPadGroupV2 => {
                    if version > ZwpTabletPadGroupV2::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZwpTabletPadGroupV2::new(state, version))
                }
                #[cfg(feature = "protocol-tablet_v2")]
                Self::ZwpTabletPadRingV2 => {
                    if version > ZwpTabletPadRingV2::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZwpTabletPadRingV2::new(state, version))
                }
                #[cfg(feature = "protocol-tablet_v2")]
                Self::ZwpTabletPadStripV2 => {
                    if version > ZwpTabletPadStripV2::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZwpTabletPadStripV2::new(state, version))
                }
                #[cfg(feature = "protocol-tablet_v2")]
                Self::ZwpTabletPadV2 => {
                    if version > ZwpTabletPadV2::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZwpTabletPadV2::new(state, version))
                }
                #[cfg(feature = "protocol-tablet_v2")]
                Self::ZwpTabletSeatV2 => {
                    if version > ZwpTabletSeatV2::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZwpTabletSeatV2::new(state, version))
                }
                #[cfg(feature = "protocol-tablet_v2")]
                Self::ZwpTabletToolV2 => {
                    if version > ZwpTabletToolV2::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZwpTabletToolV2::new(state, version))
                }
                #[cfg(feature = "protocol-tablet_v2")]
                Self::ZwpTabletV2 => {
                    if version > ZwpTabletV2::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZwpTabletV2::new(state, version))
                }
                #[cfg(feature = "protocol-viewporter")]
                Self::WpViewport => {
                    if version > WpViewport::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WpViewport::new(state, version))
                }
                #[cfg(feature = "protocol-viewporter")]
                Self::WpViewporter => {
                    if version > WpViewporter::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WpViewporter::new(state, version))
                }
                #[cfg(feature = "protocol-xdg_decoration_unstable_v1")]
                Self::ZxdgDecorationManagerV1 => {
                    if version > ZxdgDecorationManagerV1::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZxdgDecorationManagerV1::new(state, version))
                }
                #[cfg(feature = "protocol-xdg_decoration_unstable_v1")]
                Self::ZxdgToplevelDecorationV1 => {
                    if version > ZxdgToplevelDecorationV1::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZxdgToplevelDecorationV1::new(state, version))
                }
                #[cfg(feature = "protocol-xdg_shell")]
                Self::XdgPopup => {
                    if version > XdgPopup::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(XdgPopup::new(state, version))
                }
                #[cfg(feature = "protocol-xdg_shell")]
                Self::XdgPositioner => {
                    if version > XdgPositioner::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(XdgPositioner::new(state, version))
                }
                #[cfg(feature = "protocol-xdg_shell")]
                Self::XdgSurface => {
                    if version > XdgSurface::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(XdgSurface::new(state, version))
                }
                #[cfg(feature = "protocol-xdg_shell")]
                Self::XdgToplevel => {
                    if version > XdgToplevel::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(XdgToplevel::new(state, version))
                }
                #[cfg(feature = "protocol-xdg_shell")]
                Self::XdgWmBase => {
                    if version > XdgWmBase::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(XdgWmBase::new(state, version))
                }
            }
        }
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, linearize::Linearize)]
#[linearize(const)]
pub enum ObjectInterface {
    /// wl_buffer
    WlBuffer,
    /// wl_callback
    WlCallback,
    /// wl_compositor
    WlCompositor,
    /// wl_data_device
    WlDataDevice,
    /// wl_data_device_manager
    WlDataDeviceManager,
    /// wl_data_offer
    WlDataOffer,
    /// wl_data_source
    WlDataSource,
    /// wl_display
    WlDisplay,
    /// wl_fixes
    WlFixes,
    /// wl_keyboard
    WlKeyboard,
    /// wl_output
    WlOutput,
    /// wl_pointer
    WlPointer,
    /// wl_region
    WlRegion,
    /// wl_registry
    WlRegistry,
    /// wl_seat
    WlSeat,
    /// wl_shell
    WlShell,
    /// wl_shell_surface
    WlShellSurface,
    /// wl_shm
    WlShm,
    /// wl_shm_pool
    WlShmPool,
    /// wl_subcompositor
    WlSubcompositor,
    /// wl_subsurface
    WlSubsurface,
    /// wl_surface
    WlSurface,
    /// wl_touch
    WlTouch,
    /// wp_cursor_shape_device_v1
    #[cfg(feature = "protocol-cursor_shape_v1")]
    WpCursorShapeDeviceV1,
    /// wp_cursor_shape_manager_v1
    #[cfg(feature = "protocol-cursor_shape_v1")]
    WpCursorShapeManagerV1,
    /// wp_fractional_scale_manager_v1
    #[cfg(feature = "protocol-fractional_scale_v1")]
    WpFractionalScaleManagerV1,
    /// wp_fractional_scale_v1
    #[cfg(feature = "protocol-fractional_scale_v1")]
    WpFractionalScaleV1,
    /// zwp_linux_buffer_params_v1
    #[cfg(feature = "protocol-linux_dmabuf_v1")]
    ZwpLinuxBufferParamsV1,
    /// zwp_linux_dmabuf_feedback_v1
    #[cfg(feature = "protocol-linux_dmabuf_v1")]
    ZwpLinuxDmabufFeedbackV1,
    /// zwp_linux_dmabuf_v1
    #[cfg(feature = "protocol-linux_dmabuf_v1")]
    ZwpLinuxDmabufV1,
    /// wp_security_context_manager_v1
    #[cfg(feature = "protocol-security_context_v1")]
    WpSecurityContextManagerV1,
    /// wp_security_context_v1
    #[cfg(feature = "protocol-security_context_v1")]
    WpSecurityContextV1,
    /// zwp_tablet_manager_v2
    #[cfg(feature = "protocol-tablet_v2")]
    ZwpTabletManagerV2,
    /// zwp_tablet_pad_dial_v2
    #[cfg(feature = "protocol-tablet_v2")]
    ZwpTabletPadDialV2,
    /// zwp_tablet_pad_group_v2
    #[cfg(feature = "protocol-tablet_v2")]
    ZwpTabletPadGroupV2,
    /// zwp_tablet_pad_ring_v2
    #[cfg(feature = "protocol-tablet_v2")]
    ZwpTabletPadRingV2,
    /// zwp_tablet_pad_strip_v2
    #[cfg(feature = "protocol-tablet_v2")]
    ZwpTabletPadStripV2,
    /// zwp_tablet_pad_v2
    #[cfg(feature = "protocol-tablet_v2")]
    ZwpTabletPadV2,
    /// zwp_tablet_seat_v2
    #[cfg(feature = "protocol-tablet_v2")]
    ZwpTabletSeatV2,
    /// zwp_tablet_tool_v2
    #[cfg(feature = "protocol-tablet_v2")]
    ZwpTabletToolV2,
    /// zwp_tablet_v2
    #[cfg(feature = "protocol-tablet_v2")]
    ZwpTabletV2,
    /// wp_viewport
    #[cfg(feature = "protocol-viewporter")]
    WpViewport,
    /// wp_viewporter
    #[cfg(feature = "protocol-viewporter")]
    WpViewporter,
    /// zxdg_decoration_manager_v1
    #[cfg(feature = "protocol-xdg_decoration_unstable_v1")]
    ZxdgDecorationManagerV1,
    /// zxdg_toplevel_decoration_v1
    #[cfg(feature = "protocol-xdg_decoration_unstable_v1")]
    ZxdgToplevelDecorationV1,
    /// xdg_popup
    #[cfg(feature = "protocol-xdg_shell")]
    XdgPopup,
    /// xdg_positioner
    #[cfg(feature = "protocol-xdg_shell")]
    XdgPositioner,
    /// xdg_surface
    #[cfg(feature = "protocol-xdg_shell")]
    XdgSurface,
    /// xdg_toplevel
    #[cfg(feature = "protocol-xdg_shell")]
    XdgToplevel,
    /// xdg_wm_base
    #[cfg(feature = "protocol-xdg_shell")]
    XdgWmBase,
}

impl ObjectInterface {
    pub const fn name(self) -> &'static str {
        match self {
            Self::WlBuffer => "wl_buffer",
            Self::WlCallback => "wl_callback",
            Self::WlCompositor => "wl_compositor",
            Self::WlDataDevice => "wl_data_device",
            Self::WlDataDeviceManager => "wl_data_device_manager",
            Self::WlDataOffer => "wl_data_offer",
            Self::WlDataSource => "wl_data_source",
            Self::WlDisplay => "wl_display",
            Self::WlFixes => "wl_fixes",
            Self::WlKeyboard => "wl_keyboard",
            Self::WlOutput => "wl_output",
            Self::WlPointer => "wl_pointer",
            Self::WlRegion => "wl_region",
            Self::WlRegistry => "wl_registry",
            Self::WlSeat => "wl_seat",
            Self::WlShell => "wl_shell",
            Self::WlShellSurface => "wl_shell_surface",
            Self::WlShm => "wl_shm",
            Self::WlShmPool => "wl_shm_pool",
            Self::WlSubcompositor => "wl_subcompositor",
            Self::WlSubsurface => "wl_subsurface",
            Self::WlSurface => "wl_surface",
            Self::WlTouch => "wl_touch",
            #[cfg(feature = "protocol-cursor_shape_v1")]
            Self::WpCursorShapeDeviceV1 => "wp_cursor_shape_device_v1",
            #[cfg(feature = "protocol-cursor_shape_v1")]
            Self::WpCursorShapeManagerV1 => "wp_cursor_shape_manager_v1",
            #[cfg(feature = "protocol-fractional_scale_v1")]
            Self::WpFractionalScaleManagerV1 => "wp_fractional_scale_manager_v1",
            #[cfg(feature = "protocol-fractional_scale_v1")]
            Self::WpFractionalScaleV1 => "wp_fractional_scale_v1",
            #[cfg(feature = "protocol-linux_dmabuf_v1")]
            Self::ZwpLinuxBufferParamsV1 => "zwp_linux_buffer_params_v1",
            #[cfg(feature = "protocol-linux_dmabuf_v1")]
            Self::ZwpLinuxDmabufFeedbackV1 => "zwp_linux_dmabuf_feedback_v1",
            #[cfg(feature = "protocol-linux_dmabuf_v1")]
            Self::ZwpLinuxDmabufV1 => "zwp_linux_dmabuf_v1",
            #[cfg(feature = "protocol-security_context_v1")]
            Self::WpSecurityContextManagerV1 => "wp_security_context_manager_v1",
            #[cfg(feature = "protocol-security_context_v1")]
            Self::WpSecurityContextV1 => "wp_security_context_v1",
            #[cfg(feature = "protocol-tablet_v2")]
            Self::ZwpTabletManagerV2 => "zwp_tablet_manager_v2",
            #[cfg(feature = "protocol-tablet_v2")]
            Self::ZwpTabletPadDialV2 => "zwp_tablet_pad_dial_v2",
            #[cfg(feature = "protocol-tablet_v2")]
            Self::ZwpTabletPadGroupV2 => "zwp_tablet_pad_group_v2",
            #[cfg(feature = "protocol-tablet_v2")]
            Self::ZwpTabletPadRingV2 => "zwp_tablet_pad_ring_v2",
            #[cfg(feature = "protocol-tablet_v2")]
            Self::ZwpTabletPadStripV2 => "zwp_tablet_pad_strip_v2",
            #[cfg(feature = "protocol-tablet_v2")]
            Self::ZwpTabletPadV2 => "zwp_tablet_pad_v2",
            #[cfg(feature = "protocol-tablet_v2")]
            Self::ZwpTabletSeatV2 => "zwp_tablet_seat_v2",
            #[cfg(feature = "protocol-tablet_v2")]
            Self::ZwpTabletToolV2 => "zwp_tablet_tool_v2",
            #[cfg(feature = "protocol-tablet_v2")]
            Self::ZwpTabletV2 => "zwp_tablet_v2",
            #[cfg(feature = "protocol-viewporter")]
            Self::WpViewport => "wp_viewport",
            #[cfg(feature = "protocol-viewporter")]
            Self::WpViewporter => "wp_viewporter",
            #[cfg(feature = "protocol-xdg_decoration_unstable_v1")]
            Self::ZxdgDecorationManagerV1 => "zxdg_decoration_manager_v1",
            #[cfg(feature = "protocol-xdg_decoration_unstable_v1")]
            Self::ZxdgToplevelDecorationV1 => "zxdg_toplevel_decoration_v1",
            #[cfg(feature = "protocol-xdg_shell")]
            Self::XdgPopup => "xdg_popup",
            #[cfg(feature = "protocol-xdg_shell")]
            Self::XdgPositioner => "xdg_positioner",
            #[cfg(feature = "protocol-xdg_shell")]
            Self::XdgSurface => "xdg_surface",
            #[cfg(feature = "protocol-xdg_shell")]
            Self::XdgToplevel => "xdg_toplevel",
            #[cfg(feature = "protocol-xdg_shell")]
            Self::XdgWmBase => "xdg_wm_base",
        }
    }

    pub const fn xml_version(self) -> u32 {
        match self {
            Self::WlBuffer => 1,
            Self::WlCallback => 1,
            Self::WlCompositor => 7,
            Self::WlDataDevice => 4,
            Self::WlDataDeviceManager => 4,
            Self::WlDataOffer => 4,
            Self::WlDataSource => 4,
            Self::WlDisplay => 1,
            Self::WlFixes => 2,
            Self::WlKeyboard => 11,
            Self::WlOutput => 4,
            Self::WlPointer => 11,
            Self::WlRegion => 7,
            Self::WlRegistry => 1,
            Self::WlSeat => 11,
            Self::WlShell => 1,
            Self::WlShellSurface => 1,
            Self::WlShm => 3,
            Self::WlShmPool => 3,
            Self::WlSubcompositor => 1,
            Self::WlSubsurface => 1,
            Self::WlSurface => 7,
            Self::WlTouch => 11,
            #[cfg(feature = "protocol-cursor_shape_v1")]
            Self::WpCursorShapeDeviceV1 => 2,
            #[cfg(feature = "protocol-cursor_shape_v1")]
            Self::WpCursorShapeManagerV1 => 2,
            #[cfg(feature = "protocol-fractional_scale_v1")]
            Self::WpFractionalScaleManagerV1 => 1,
            #[cfg(feature = "protocol-fractional_scale_v1")]
            Self::WpFractionalScaleV1 => 1,
            #[cfg(feature = "protocol-linux_dmabuf_v1")]
            Self::ZwpLinuxBufferParamsV1 => 6,
            #[cfg(feature = "protocol-linux_dmabuf_v1")]
            Self::ZwpLinuxDmabufFeedbackV1 => 6,
            #[cfg(feature = "protocol-linux_dmabuf_v1")]
            Self::ZwpLinuxDmabufV1 => 6,
            #[cfg(feature = "protocol-security_context_v1")]
            Self::WpSecurityContextManagerV1 => 1,
            #[cfg(feature = "protocol-security_context_v1")]
            Self::WpSecurityContextV1 => 1,
            #[cfg(feature = "protocol-tablet_v2")]
            Self::ZwpTabletManagerV2 => 2,
            #[cfg(feature = "protocol-tablet_v2")]
            Self::ZwpTabletPadDialV2 => 2,
            #[cfg(feature = "protocol-tablet_v2")]
            Self::ZwpTabletPadGroupV2 => 2,
            #[cfg(feature = "protocol-tablet_v2")]
            Self::ZwpTabletPadRingV2 => 2,
            #[cfg(feature = "protocol-tablet_v2")]
            Self::ZwpTabletPadStripV2 => 2,
            #[cfg(feature = "protocol-tablet_v2")]
            Self::ZwpTabletPadV2 => 2,
            #[cfg(feature = "protocol-tablet_v2")]
            Self::ZwpTabletSeatV2 => 2,
            #[cfg(feature = "protocol-tablet_v2")]
            Self::ZwpTabletToolV2 => 2,
            #[cfg(feature = "protocol-tablet_v2")]
            Self::ZwpTabletV2 => 2,
            #[cfg(feature = "protocol-viewporter")]
            Self::WpViewport => 1,
            #[cfg(feature = "protocol-viewporter")]
            Self::WpViewporter => 1,
            #[cfg(feature = "protocol-xdg_decoration_unstable_v1")]
            Self::ZxdgDecorationManagerV1 => 2,
            #[cfg(feature = "protocol-xdg_decoration_unstable_v1")]
            Self::ZxdgToplevelDecorationV1 => 2,
            #[cfg(feature = "protocol-xdg_shell")]
            Self::XdgPopup => 7,
            #[cfg(feature = "protocol-xdg_shell")]
            Self::XdgPositioner => 7,
            #[cfg(feature = "protocol-xdg_shell")]
            Self::XdgSurface => 7,
            #[cfg(feature = "protocol-xdg_shell")]
            Self::XdgToplevel => 7,
            #[cfg(feature = "protocol-xdg_shell")]
            Self::XdgWmBase => 7,
        }
    }
}
