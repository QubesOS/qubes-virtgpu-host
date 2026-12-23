pub mod wayland;
pub mod cursor_shape_v1;
pub mod fractional_scale_v1;
pub mod linux_dmabuf_v1;
pub mod pointer_gestures_unstable_v1;
pub mod security_context_v1;
pub mod single_pixel_buffer_v1;
pub mod tablet_v2;
pub mod viewporter;
pub mod xdg_decoration_unstable_v1;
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
    pub(super) use super::cursor_shape_v1::wp_cursor_shape_device_v1::WpCursorShapeDeviceV1;
    pub(super) use super::cursor_shape_v1::wp_cursor_shape_device_v1::WpCursorShapeDeviceV1Shape;
    pub(super) use super::cursor_shape_v1::wp_cursor_shape_device_v1::WpCursorShapeDeviceV1Error;
    pub(super) use super::cursor_shape_v1::wp_cursor_shape_manager_v1::WpCursorShapeManagerV1;
    pub(super) use super::fractional_scale_v1::wp_fractional_scale_manager_v1::WpFractionalScaleManagerV1;
    pub(super) use super::fractional_scale_v1::wp_fractional_scale_manager_v1::WpFractionalScaleManagerV1Error;
    pub(super) use super::fractional_scale_v1::wp_fractional_scale_v1::WpFractionalScaleV1;
    pub(super) use super::linux_dmabuf_v1::zwp_linux_buffer_params_v1::ZwpLinuxBufferParamsV1;
    pub(super) use super::linux_dmabuf_v1::zwp_linux_buffer_params_v1::ZwpLinuxBufferParamsV1Error;
    pub(super) use super::linux_dmabuf_v1::zwp_linux_buffer_params_v1::ZwpLinuxBufferParamsV1Flags;
    pub(super) use super::linux_dmabuf_v1::zwp_linux_dmabuf_feedback_v1::ZwpLinuxDmabufFeedbackV1;
    pub(super) use super::linux_dmabuf_v1::zwp_linux_dmabuf_feedback_v1::ZwpLinuxDmabufFeedbackV1TrancheFlags;
    pub(super) use super::linux_dmabuf_v1::zwp_linux_dmabuf_v1::ZwpLinuxDmabufV1;
    pub(super) use super::pointer_gestures_unstable_v1::zwp_pointer_gesture_hold_v1::ZwpPointerGestureHoldV1;
    pub(super) use super::pointer_gestures_unstable_v1::zwp_pointer_gesture_pinch_v1::ZwpPointerGesturePinchV1;
    pub(super) use super::pointer_gestures_unstable_v1::zwp_pointer_gesture_swipe_v1::ZwpPointerGestureSwipeV1;
    pub(super) use super::pointer_gestures_unstable_v1::zwp_pointer_gestures_v1::ZwpPointerGesturesV1;
    pub(super) use super::security_context_v1::wp_security_context_manager_v1::WpSecurityContextManagerV1;
    pub(super) use super::security_context_v1::wp_security_context_manager_v1::WpSecurityContextManagerV1Error;
    pub(super) use super::security_context_v1::wp_security_context_v1::WpSecurityContextV1;
    pub(super) use super::security_context_v1::wp_security_context_v1::WpSecurityContextV1Error;
    pub(super) use super::single_pixel_buffer_v1::wp_single_pixel_buffer_manager_v1::WpSinglePixelBufferManagerV1;
    pub(super) use super::tablet_v2::zwp_tablet_manager_v2::ZwpTabletManagerV2;
    pub(super) use super::tablet_v2::zwp_tablet_pad_dial_v2::ZwpTabletPadDialV2;
    pub(super) use super::tablet_v2::zwp_tablet_pad_group_v2::ZwpTabletPadGroupV2;
    pub(super) use super::tablet_v2::zwp_tablet_pad_ring_v2::ZwpTabletPadRingV2;
    pub(super) use super::tablet_v2::zwp_tablet_pad_ring_v2::ZwpTabletPadRingV2Source;
    pub(super) use super::tablet_v2::zwp_tablet_pad_strip_v2::ZwpTabletPadStripV2;
    pub(super) use super::tablet_v2::zwp_tablet_pad_strip_v2::ZwpTabletPadStripV2Source;
    pub(super) use super::tablet_v2::zwp_tablet_pad_v2::ZwpTabletPadV2;
    pub(super) use super::tablet_v2::zwp_tablet_pad_v2::ZwpTabletPadV2ButtonState;
    pub(super) use super::tablet_v2::zwp_tablet_seat_v2::ZwpTabletSeatV2;
    pub(super) use super::tablet_v2::zwp_tablet_tool_v2::ZwpTabletToolV2;
    pub(super) use super::tablet_v2::zwp_tablet_tool_v2::ZwpTabletToolV2Type;
    pub(super) use super::tablet_v2::zwp_tablet_tool_v2::ZwpTabletToolV2Capability;
    pub(super) use super::tablet_v2::zwp_tablet_tool_v2::ZwpTabletToolV2ButtonState;
    pub(super) use super::tablet_v2::zwp_tablet_tool_v2::ZwpTabletToolV2Error;
    pub(super) use super::tablet_v2::zwp_tablet_v2::ZwpTabletV2;
    pub(super) use super::tablet_v2::zwp_tablet_v2::ZwpTabletV2Bustype;
    pub(super) use super::viewporter::wp_viewport::WpViewport;
    pub(super) use super::viewporter::wp_viewport::WpViewportError;
    pub(super) use super::viewporter::wp_viewporter::WpViewporter;
    pub(super) use super::viewporter::wp_viewporter::WpViewporterError;
    pub(super) use super::xdg_decoration_unstable_v1::zxdg_decoration_manager_v1::ZxdgDecorationManagerV1;
    pub(super) use super::xdg_decoration_unstable_v1::zxdg_toplevel_decoration_v1::ZxdgToplevelDecorationV1;
    pub(super) use super::xdg_decoration_unstable_v1::zxdg_toplevel_decoration_v1::ZxdgToplevelDecorationV1Error;
    pub(super) use super::xdg_decoration_unstable_v1::zxdg_toplevel_decoration_v1::ZxdgToplevelDecorationV1Mode;
    pub(super) use super::xdg_shell::xdg_popup::XdgPopup;
    pub(super) use super::xdg_shell::xdg_popup::XdgPopupError;
    pub(super) use super::xdg_shell::xdg_positioner::XdgPositioner;
    pub(super) use super::xdg_shell::xdg_positioner::XdgPositionerError;
    pub(super) use super::xdg_shell::xdg_positioner::XdgPositionerAnchor;
    pub(super) use super::xdg_shell::xdg_positioner::XdgPositionerGravity;
    pub(super) use super::xdg_shell::xdg_positioner::XdgPositionerConstraintAdjustment;
    pub(super) use super::xdg_shell::xdg_surface::XdgSurface;
    pub(super) use super::xdg_shell::xdg_surface::XdgSurfaceError;
    pub(super) use super::xdg_shell::xdg_toplevel::XdgToplevel;
    pub(super) use super::xdg_shell::xdg_toplevel::XdgToplevelError;
    pub(super) use super::xdg_shell::xdg_toplevel::XdgToplevelResizeEdge;
    pub(super) use super::xdg_shell::xdg_toplevel::XdgToplevelState;
    pub(super) use super::xdg_shell::xdg_toplevel::XdgToplevelWmCapabilities;
    pub(super) use super::xdg_shell::xdg_wm_base::XdgWmBase;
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
            static INTERFACES: std::sync::LazyLock<std::collections::HashMap<&'static str, ObjectInterface>> = std::sync::LazyLock::new(|| std::collections::HashMap::from([
                ("wl_buffer", ObjectInterface::WlBuffer),
                ("wl_callback", ObjectInterface::WlCallback),
                ("wl_compositor", ObjectInterface::WlCompositor),
                ("wl_data_device", ObjectInterface::WlDataDevice),
                ("wl_data_device_manager", ObjectInterface::WlDataDeviceManager),
                ("wl_data_offer", ObjectInterface::WlDataOffer),
                ("wl_data_source", ObjectInterface::WlDataSource),
                ("wl_display", ObjectInterface::WlDisplay),
                ("wl_fixes", ObjectInterface::WlFixes),
                ("wl_keyboard", ObjectInterface::WlKeyboard),
                ("wl_output", ObjectInterface::WlOutput),
                ("wl_pointer", ObjectInterface::WlPointer),
                ("wl_region", ObjectInterface::WlRegion),
                ("wl_registry", ObjectInterface::WlRegistry),
                ("wl_seat", ObjectInterface::WlSeat),
                ("wl_shm", ObjectInterface::WlShm),
                ("wl_shm_pool", ObjectInterface::WlShmPool),
                ("wl_subcompositor", ObjectInterface::WlSubcompositor),
                ("wl_subsurface", ObjectInterface::WlSubsurface),
                ("wl_surface", ObjectInterface::WlSurface),
                ("wl_touch", ObjectInterface::WlTouch),
                ("wp_cursor_shape_device_v1", ObjectInterface::WpCursorShapeDeviceV1),
                ("wp_cursor_shape_manager_v1", ObjectInterface::WpCursorShapeManagerV1),
                ("wp_fractional_scale_manager_v1", ObjectInterface::WpFractionalScaleManagerV1),
                ("wp_fractional_scale_v1", ObjectInterface::WpFractionalScaleV1),
                ("zwp_linux_buffer_params_v1", ObjectInterface::ZwpLinuxBufferParamsV1),
                ("zwp_linux_dmabuf_feedback_v1", ObjectInterface::ZwpLinuxDmabufFeedbackV1),
                ("zwp_linux_dmabuf_v1", ObjectInterface::ZwpLinuxDmabufV1),
                ("zwp_pointer_gesture_hold_v1", ObjectInterface::ZwpPointerGestureHoldV1),
                ("zwp_pointer_gesture_pinch_v1", ObjectInterface::ZwpPointerGesturePinchV1),
                ("zwp_pointer_gesture_swipe_v1", ObjectInterface::ZwpPointerGestureSwipeV1),
                ("zwp_pointer_gestures_v1", ObjectInterface::ZwpPointerGesturesV1),
                ("wp_security_context_manager_v1", ObjectInterface::WpSecurityContextManagerV1),
                ("wp_security_context_v1", ObjectInterface::WpSecurityContextV1),
                ("zwp_tablet_manager_v2", ObjectInterface::ZwpTabletManagerV2),
                ("zwp_tablet_pad_dial_v2", ObjectInterface::ZwpTabletPadDialV2),
                ("zwp_tablet_pad_group_v2", ObjectInterface::ZwpTabletPadGroupV2),
                ("zwp_tablet_pad_ring_v2", ObjectInterface::ZwpTabletPadRingV2),
                ("zwp_tablet_pad_strip_v2", ObjectInterface::ZwpTabletPadStripV2),
                ("zwp_tablet_pad_v2", ObjectInterface::ZwpTabletPadV2),
                ("zwp_tablet_seat_v2", ObjectInterface::ZwpTabletSeatV2),
                ("zwp_tablet_tool_v2", ObjectInterface::ZwpTabletToolV2),
                ("zwp_tablet_v2", ObjectInterface::ZwpTabletV2),
                ("wp_single_pixel_buffer_manager_v1", ObjectInterface::WpSinglePixelBufferManagerV1),
                ("wp_viewport", ObjectInterface::WpViewport),
                ("wp_viewporter", ObjectInterface::WpViewporter),
                ("zxdg_decoration_manager_v1", ObjectInterface::ZxdgDecorationManagerV1),
                ("zxdg_toplevel_decoration_v1", ObjectInterface::ZxdgToplevelDecorationV1),
                ("xdg_popup", ObjectInterface::XdgPopup),
                ("xdg_positioner", ObjectInterface::XdgPositioner),
                ("xdg_surface", ObjectInterface::XdgSurface),
                ("xdg_toplevel", ObjectInterface::XdgToplevel),
                ("xdg_wm_base", ObjectInterface::XdgWmBase),
            ]));
            INTERFACES.get(interface).copied()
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
                Self::WpCursorShapeDeviceV1 => {
                    if version > WpCursorShapeDeviceV1::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WpCursorShapeDeviceV1::new(state, version))
                }
                Self::WpCursorShapeManagerV1 => {
                    if version > WpCursorShapeManagerV1::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WpCursorShapeManagerV1::new(state, version))
                }
                Self::WpFractionalScaleManagerV1 => {
                    if version > WpFractionalScaleManagerV1::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WpFractionalScaleManagerV1::new(state, version))
                }
                Self::WpFractionalScaleV1 => {
                    if version > WpFractionalScaleV1::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WpFractionalScaleV1::new(state, version))
                }
                Self::ZwpLinuxBufferParamsV1 => {
                    if version > ZwpLinuxBufferParamsV1::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZwpLinuxBufferParamsV1::new(state, version))
                }
                Self::ZwpLinuxDmabufFeedbackV1 => {
                    if version > ZwpLinuxDmabufFeedbackV1::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZwpLinuxDmabufFeedbackV1::new(state, version))
                }
                Self::ZwpLinuxDmabufV1 => {
                    if version > ZwpLinuxDmabufV1::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZwpLinuxDmabufV1::new(state, version))
                }
                Self::ZwpPointerGestureHoldV1 => {
                    if version > ZwpPointerGestureHoldV1::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZwpPointerGestureHoldV1::new(state, version))
                }
                Self::ZwpPointerGesturePinchV1 => {
                    if version > ZwpPointerGesturePinchV1::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZwpPointerGesturePinchV1::new(state, version))
                }
                Self::ZwpPointerGestureSwipeV1 => {
                    if version > ZwpPointerGestureSwipeV1::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZwpPointerGestureSwipeV1::new(state, version))
                }
                Self::ZwpPointerGesturesV1 => {
                    if version > ZwpPointerGesturesV1::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZwpPointerGesturesV1::new(state, version))
                }
                Self::WpSecurityContextManagerV1 => {
                    if version > WpSecurityContextManagerV1::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WpSecurityContextManagerV1::new(state, version))
                }
                Self::WpSecurityContextV1 => {
                    if version > WpSecurityContextV1::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WpSecurityContextV1::new(state, version))
                }
                Self::ZwpTabletManagerV2 => {
                    if version > ZwpTabletManagerV2::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZwpTabletManagerV2::new(state, version))
                }
                Self::ZwpTabletPadDialV2 => {
                    if version > ZwpTabletPadDialV2::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZwpTabletPadDialV2::new(state, version))
                }
                Self::ZwpTabletPadGroupV2 => {
                    if version > ZwpTabletPadGroupV2::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZwpTabletPadGroupV2::new(state, version))
                }
                Self::ZwpTabletPadRingV2 => {
                    if version > ZwpTabletPadRingV2::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZwpTabletPadRingV2::new(state, version))
                }
                Self::ZwpTabletPadStripV2 => {
                    if version > ZwpTabletPadStripV2::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZwpTabletPadStripV2::new(state, version))
                }
                Self::ZwpTabletPadV2 => {
                    if version > ZwpTabletPadV2::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZwpTabletPadV2::new(state, version))
                }
                Self::ZwpTabletSeatV2 => {
                    if version > ZwpTabletSeatV2::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZwpTabletSeatV2::new(state, version))
                }
                Self::ZwpTabletToolV2 => {
                    if version > ZwpTabletToolV2::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZwpTabletToolV2::new(state, version))
                }
                Self::ZwpTabletV2 => {
                    if version > ZwpTabletV2::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZwpTabletV2::new(state, version))
                }
                Self::WpSinglePixelBufferManagerV1 => {
                    if version > WpSinglePixelBufferManagerV1::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WpSinglePixelBufferManagerV1::new(state, version))
                }
                Self::WpViewport => {
                    if version > WpViewport::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WpViewport::new(state, version))
                }
                Self::WpViewporter => {
                    if version > WpViewporter::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(WpViewporter::new(state, version))
                }
                Self::ZxdgDecorationManagerV1 => {
                    if version > ZxdgDecorationManagerV1::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZxdgDecorationManagerV1::new(state, version))
                }
                Self::ZxdgToplevelDecorationV1 => {
                    if version > ZxdgToplevelDecorationV1::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(ZxdgToplevelDecorationV1::new(state, version))
                }
                Self::XdgPopup => {
                    if version > XdgPopup::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(XdgPopup::new(state, version))
                }
                Self::XdgPositioner => {
                    if version > XdgPositioner::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(XdgPositioner::new(state, version))
                }
                Self::XdgSurface => {
                    if version > XdgSurface::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(XdgSurface::new(state, version))
                }
                Self::XdgToplevel => {
                    if version > XdgToplevel::XML_VERSION {
                        return Err(ObjectError(ObjectErrorKind::MaxVersion(self, version)));
                    }
                    Ok(XdgToplevel::new(state, version))
                }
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

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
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
    WpCursorShapeDeviceV1,
    /// wp_cursor_shape_manager_v1
    WpCursorShapeManagerV1,
    /// wp_fractional_scale_manager_v1
    WpFractionalScaleManagerV1,
    /// wp_fractional_scale_v1
    WpFractionalScaleV1,
    /// zwp_linux_buffer_params_v1
    ZwpLinuxBufferParamsV1,
    /// zwp_linux_dmabuf_feedback_v1
    ZwpLinuxDmabufFeedbackV1,
    /// zwp_linux_dmabuf_v1
    ZwpLinuxDmabufV1,
    /// zwp_pointer_gesture_hold_v1
    ZwpPointerGestureHoldV1,
    /// zwp_pointer_gesture_pinch_v1
    ZwpPointerGesturePinchV1,
    /// zwp_pointer_gesture_swipe_v1
    ZwpPointerGestureSwipeV1,
    /// zwp_pointer_gestures_v1
    ZwpPointerGesturesV1,
    /// wp_security_context_manager_v1
    WpSecurityContextManagerV1,
    /// wp_security_context_v1
    WpSecurityContextV1,
    /// zwp_tablet_manager_v2
    ZwpTabletManagerV2,
    /// zwp_tablet_pad_dial_v2
    ZwpTabletPadDialV2,
    /// zwp_tablet_pad_group_v2
    ZwpTabletPadGroupV2,
    /// zwp_tablet_pad_ring_v2
    ZwpTabletPadRingV2,
    /// zwp_tablet_pad_strip_v2
    ZwpTabletPadStripV2,
    /// zwp_tablet_pad_v2
    ZwpTabletPadV2,
    /// zwp_tablet_seat_v2
    ZwpTabletSeatV2,
    /// zwp_tablet_tool_v2
    ZwpTabletToolV2,
    /// zwp_tablet_v2
    ZwpTabletV2,
    /// wp_single_pixel_buffer_manager_v1
    WpSinglePixelBufferManagerV1,
    /// wp_viewport
    WpViewport,
    /// wp_viewporter
    WpViewporter,
    /// zxdg_decoration_manager_v1
    ZxdgDecorationManagerV1,
    /// zxdg_toplevel_decoration_v1
    ZxdgToplevelDecorationV1,
    /// xdg_popup
    XdgPopup,
    /// xdg_positioner
    XdgPositioner,
    /// xdg_surface
    XdgSurface,
    /// xdg_toplevel
    XdgToplevel,
    /// xdg_wm_base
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
            Self::WlShm => "wl_shm",
            Self::WlShmPool => "wl_shm_pool",
            Self::WlSubcompositor => "wl_subcompositor",
            Self::WlSubsurface => "wl_subsurface",
            Self::WlSurface => "wl_surface",
            Self::WlTouch => "wl_touch",
            Self::WpCursorShapeDeviceV1 => "wp_cursor_shape_device_v1",
            Self::WpCursorShapeManagerV1 => "wp_cursor_shape_manager_v1",
            Self::WpFractionalScaleManagerV1 => "wp_fractional_scale_manager_v1",
            Self::WpFractionalScaleV1 => "wp_fractional_scale_v1",
            Self::ZwpLinuxBufferParamsV1 => "zwp_linux_buffer_params_v1",
            Self::ZwpLinuxDmabufFeedbackV1 => "zwp_linux_dmabuf_feedback_v1",
            Self::ZwpLinuxDmabufV1 => "zwp_linux_dmabuf_v1",
            Self::ZwpPointerGestureHoldV1 => "zwp_pointer_gesture_hold_v1",
            Self::ZwpPointerGesturePinchV1 => "zwp_pointer_gesture_pinch_v1",
            Self::ZwpPointerGestureSwipeV1 => "zwp_pointer_gesture_swipe_v1",
            Self::ZwpPointerGesturesV1 => "zwp_pointer_gestures_v1",
            Self::WpSecurityContextManagerV1 => "wp_security_context_manager_v1",
            Self::WpSecurityContextV1 => "wp_security_context_v1",
            Self::ZwpTabletManagerV2 => "zwp_tablet_manager_v2",
            Self::ZwpTabletPadDialV2 => "zwp_tablet_pad_dial_v2",
            Self::ZwpTabletPadGroupV2 => "zwp_tablet_pad_group_v2",
            Self::ZwpTabletPadRingV2 => "zwp_tablet_pad_ring_v2",
            Self::ZwpTabletPadStripV2 => "zwp_tablet_pad_strip_v2",
            Self::ZwpTabletPadV2 => "zwp_tablet_pad_v2",
            Self::ZwpTabletSeatV2 => "zwp_tablet_seat_v2",
            Self::ZwpTabletToolV2 => "zwp_tablet_tool_v2",
            Self::ZwpTabletV2 => "zwp_tablet_v2",
            Self::WpSinglePixelBufferManagerV1 => "wp_single_pixel_buffer_manager_v1",
            Self::WpViewport => "wp_viewport",
            Self::WpViewporter => "wp_viewporter",
            Self::ZxdgDecorationManagerV1 => "zxdg_decoration_manager_v1",
            Self::ZxdgToplevelDecorationV1 => "zxdg_toplevel_decoration_v1",
            Self::XdgPopup => "xdg_popup",
            Self::XdgPositioner => "xdg_positioner",
            Self::XdgSurface => "xdg_surface",
            Self::XdgToplevel => "xdg_toplevel",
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
            Self::WlShm => 3,
            Self::WlShmPool => 3,
            Self::WlSubcompositor => 1,
            Self::WlSubsurface => 1,
            Self::WlSurface => 7,
            Self::WlTouch => 11,
            Self::WpCursorShapeDeviceV1 => 2,
            Self::WpCursorShapeManagerV1 => 2,
            Self::WpFractionalScaleManagerV1 => 1,
            Self::WpFractionalScaleV1 => 1,
            Self::ZwpLinuxBufferParamsV1 => 6,
            Self::ZwpLinuxDmabufFeedbackV1 => 6,
            Self::ZwpLinuxDmabufV1 => 6,
            Self::ZwpPointerGestureHoldV1 => 3,
            Self::ZwpPointerGesturePinchV1 => 3,
            Self::ZwpPointerGestureSwipeV1 => 3,
            Self::ZwpPointerGesturesV1 => 3,
            Self::WpSecurityContextManagerV1 => 1,
            Self::WpSecurityContextV1 => 1,
            Self::ZwpTabletManagerV2 => 2,
            Self::ZwpTabletPadDialV2 => 2,
            Self::ZwpTabletPadGroupV2 => 2,
            Self::ZwpTabletPadRingV2 => 2,
            Self::ZwpTabletPadStripV2 => 2,
            Self::ZwpTabletPadV2 => 2,
            Self::ZwpTabletSeatV2 => 2,
            Self::ZwpTabletToolV2 => 2,
            Self::ZwpTabletV2 => 2,
            Self::WpSinglePixelBufferManagerV1 => 1,
            Self::WpViewport => 1,
            Self::WpViewporter => 1,
            Self::ZxdgDecorationManagerV1 => 2,
            Self::ZxdgToplevelDecorationV1 => 2,
            Self::XdgPopup => 7,
            Self::XdgPositioner => 7,
            Self::XdgSurface => 7,
            Self::XdgToplevel => 7,
            Self::XdgWmBase => 7,
        }
    }
}
