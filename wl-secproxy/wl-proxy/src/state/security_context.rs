use {
    super::{State, StateError, StateErrorKind},
    crate::{
        object::{Object, ObjectCoreApi, ObjectError},
        protocols::{
            ObjectInterface,
            security_context_v1::wp_security_context_manager_v1::WpSecurityContextManagerV1,
            wayland::{
                wl_callback::{WlCallback, WlCallbackHandler},
                wl_registry::{WlRegistry, WlRegistryHandler},
            },
        },
    },
    std::{cell::Cell, os::fd::OwnedFd, rc::Rc},
};

#[derive(Clone)]
pub struct SecurityContextMetadata {
    pub sandbox_engine: String,
    pub app_id: Option<String>,
}

pub(super) struct SecurityContextSetup {
    pub(super) server_fd: Rc<OwnedFd>,
    pub(super) close_fd: OwnedFd,
}

#[derive(Default)]
struct Handshake {
    manager_name: Cell<Option<u32>>,
    first_sync_done: Cell<bool>,
    second_sync_done: Cell<bool>,
}

struct RegistryHandler {
    handshake: Rc<Handshake>,
}

impl WlRegistryHandler for RegistryHandler {
    fn handle_global(
        &mut self,
        _slf: &Rc<WlRegistry>,
        name: u32,
        interface: ObjectInterface,
        _version: u32,
    ) {
        if interface == ObjectInterface::WpSecurityContextManagerV1 {
            self.handshake.manager_name.set(Some(name));
        }
    }

    fn handle_global_remove(&mut self, _slf: &Rc<WlRegistry>, name: u32) {
        if self.handshake.manager_name.get() == Some(name) {
            self.handshake.manager_name.set(None);
        }
    }
}

struct CallbackHandler {
    handshake: Rc<Handshake>,
    second: bool,
}

impl WlCallbackHandler for CallbackHandler {
    fn handle_done(&mut self, slf: &Rc<WlCallback>, _callback_data: u32) {
        slf.unset_handler();
        if self.second {
            self.handshake.second_sync_done.set(true);
        } else {
            self.handshake.first_sync_done.set(true);
        }
    }
}

fn io_error(error: impl Into<std::io::Error>) -> StateError {
    StateErrorKind::SecurityContextIo(error.into()).into()
}

fn object_error(error: ObjectError) -> StateError {
    StateErrorKind::SecurityContextRequest(error).into()
}

pub(super) fn establish(
    state: &Rc<State>,
    metadata: &SecurityContextMetadata,
) -> Result<Option<SecurityContextSetup>, StateError> {
    let display = state.display();
    let registry = display.new_try_send_get_registry().map_err(object_error)?;
    let first_sync = display.new_try_send_sync().map_err(object_error)?;
    let handshake = Rc::new(Handshake::default());
    registry.set_handler(RegistryHandler {
        handshake: handshake.clone(),
    });
    first_sync.set_handler(CallbackHandler {
        handshake: handshake.clone(),
        second: false,
    });
    while !handshake.first_sync_done.get() {
        state.dispatch_blocking()?;
    }
    registry.set_forward_to_client(false);
    registry.unset_handler();

    let Some(name) = handshake.manager_name.get() else {
        log::info!("host compositor does not provide security-context-manager-v1");
        return Ok(None);
    };
    let Some(app_id) = metadata.app_id.as_deref().filter(|id| !id.is_empty()) else {
        return Err(StateErrorKind::SecurityContextAppId.into());
    };
    let listener = rustix::net::socket_with(
        rustix::net::AddressFamily::UNIX,
        rustix::net::SocketType::STREAM,
        rustix::net::SocketFlags::CLOEXEC | rustix::net::SocketFlags::NONBLOCK,
        None,
    )
    .map_err(io_error)?;
    rustix::net::bind(&listener, &rustix::net::SocketAddrUnix::new_unnamed()).map_err(io_error)?;
    rustix::net::listen(&listener, 1).map_err(io_error)?;
    let address = rustix::net::getsockname(&listener).map_err(io_error)?;
    let (close_read, close_write) = std::io::pipe().map_err(io_error)?;
    let close_read: OwnedFd = close_read.into();
    let close_write: OwnedFd = close_write.into();
    let listener = Rc::new(listener);
    let close_read = Rc::new(close_read);

    let manager = state.create_object::<WpSecurityContextManagerV1>(1);
    registry
        .try_send_bind(name, manager.clone())
        .map_err(object_error)?;
    let context = manager
        .new_try_send_create_listener(&listener, &close_read)
        .map_err(object_error)?;
    context
        .try_send_set_sandbox_engine(&metadata.sandbox_engine)
        .map_err(object_error)?;
    context.try_send_set_app_id(app_id).map_err(object_error)?;
    context.try_send_commit().map_err(object_error)?;
    let second_sync = display.new_try_send_sync().map_err(object_error)?;
    second_sync.set_handler(CallbackHandler {
        handshake: handshake.clone(),
        second: true,
    });
    while !handshake.second_sync_done.get() {
        state.dispatch_blocking()?;
    }

    let server_fd = rustix::net::socket_with(
        rustix::net::AddressFamily::UNIX,
        rustix::net::SocketType::STREAM,
        rustix::net::SocketFlags::CLOEXEC,
        None,
    )
    .map_err(io_error)?;
    rustix::net::connect(&server_fd, &address).map_err(io_error)?;
    log::info!("reestablished host compositor connection with security-context");
    Ok(Some(SecurityContextSetup {
        server_fd: Rc::new(server_fd),
        close_fd: close_write,
    }))
}
