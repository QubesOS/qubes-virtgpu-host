//! A Wayland proxy providing window decorations, primarily designed for making it easy
//! to distinguish where a window came from (in case of virtual machines and remote
//! connections).
//!
//! The proxy can be used in two ways:
//!
//! - As a standalone executable (see `main.rs`) that accepts client connections on a
//!   `wayland-N` socket via [`run_standalone`].
//! - As an in-process library (see [`SecProxy`]) where the host application feeds
//!   client sockets and drives the event loop manually. This is intended for
//!   integration with the rutabaga cross-domain component, where the "client" socket
//!   is the virtio-gpu cross-domain channel from an untrusted guest.

use std::{fmt, os::fd::OwnedFd, rc::Rc};

use wl_proxy::{
    baseline::Baseline,
    client::Client,
    state::{State, StateError},
};

mod buffer;
mod client_buffer;
mod deco;
mod globals;
mod seat;
mod util;
mod xdg;

/// Errors emitted by the proxy.
#[derive(Debug)]
pub enum ProxyError {
    /// An error from the underlying wl-proxy state.
    State(StateError),
    /// An I/O error (e.g. creating a memfd for decoration buffers).
    Io(std::io::Error),
    /// The compositor does not support a required global.
    MissingGlobal(&'static str),
}

impl fmt::Display for ProxyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::State(e) => write!(f, "wayland proxy state error: {e}"),
            Self::Io(e) => write!(f, "I/O error: {e}"),
            Self::MissingGlobal(name) => {
                write!(f, "server does not support required global {name}")
            }
        }
    }
}

impl std::error::Error for ProxyError {}

impl From<StateError> for ProxyError {
    fn from(e: StateError) -> Self {
        Self::State(e)
    }
}

impl From<std::io::Error> for ProxyError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

impl From<rustix::io::Errno> for ProxyError {
    fn from(e: rustix::io::Errno) -> Self {
        Self::Io(e.into())
    }
}

/// The background color of the decorations, as non-premultiplied sRGB RGBA.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BgColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl BgColor {
    /// Parses a hex color string of the form `#rrggbbaa` or `#rrggbb`.
    pub fn from_hex(s: &str) -> Result<Self, ProxyError> {
        let s = s.strip_prefix('#').unwrap_or(s);
        let (r, g, b, a) = match s.len() {
            6 => (
                u8::from_str_radix(&s[0..2], 16),
                u8::from_str_radix(&s[2..4], 16),
                u8::from_str_radix(&s[4..6], 16),
                Ok(0xff),
            ),
            8 => (
                u8::from_str_radix(&s[0..2], 16),
                u8::from_str_radix(&s[2..4], 16),
                u8::from_str_radix(&s[4..6], 16),
                u8::from_str_radix(&s[6..8], 16),
            ),
            _ => {
                return Err(ProxyError::Io(std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    format!("invalid color hex length: {s:?}"),
                )));
            }
        };
        let parse_err = |e: std::num::ParseIntError| {
            ProxyError::Io(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("invalid color hex: {e}"),
            ))
        };
        Ok(Self {
            r: r.map_err(parse_err)?,
            g: g.map_err(parse_err)?,
            b: b.map_err(parse_err)?,
            a: a.map_err(parse_err)?,
        })
    }

    /// Returns the premultiplied ARGB8888 pixel value for this color.
    ///
    /// When `active` is false, the chroma is scaled down to dim the decoration
    /// for inactive windows.
    pub fn to_argb8888(&self, active: bool) -> u32 {
        let (r, g, b) = if active {
            (self.r, self.g, self.b)
        } else {
            // Dim inactive windows by scaling RGB towards the alpha-weighted gray.
            let scale = |c: u8| ((u16::from(c) * 6) / 10) as u8;
            (scale(self.r), scale(self.g), scale(self.b))
        };
        let a = u32::from(self.a);
        // Premultiply alpha.
        let r = (u32::from(r) * a + 127) / 255;
        let g = (u32::from(g) * a + 127) / 255;
        let b = (u32::from(b) * a + 127) / 255;
        u32::from_be_bytes([self.a, r as u8, g as u8, b as u8])
    }
}

impl Default for BgColor {
    fn default() -> Self {
        // #8ff0a4fa
        Self {
            r: 0x8f,
            g: 0xf0,
            b: 0xa4,
            a: 0xfa,
        }
    }
}

/// Configuration for the security proxy.
#[derive(Debug, Clone, Copy)]
pub struct SecProxyConfig {
    /// The background color of the decorations.
    pub background: BgColor,
    /// The thickness of the decorations in pixels.
    pub thickness: u8,
}

impl Default for SecProxyConfig {
    fn default() -> Self {
        Self {
            background: BgColor::default(),
            thickness: 4,
        }
    }
}

/// An in-process Wayland security proxy.
///
/// This wraps a [`wl_proxy::state::State`] that is connected to a host compositor
/// on one side and accepts client connections on the other. It is designed to be
/// embedded into a host application (such as the rutabaga cross-domain component)
/// where client sockets arrive from an external source (e.g. a virtio-gpu
/// cross-domain channel from an untrusted guest) and the event loop is driven
/// externally via [`SecProxy::poll_fd`] and [`SecProxy::dispatch_available`].
///
/// The state is `!Send` (it uses `Rc`/`RefCell` internally); the entire proxy must
/// live on a single thread.
pub struct SecProxy {
    state: Rc<State>,
    config: SecProxyConfig,
}

impl SecProxy {
    /// Creates a new proxy connected to the compositor via `server_fd`.
    ///
    /// The `server_fd` should be a connected `SOCK_STREAM` unix socket to the host
    /// compositor's Wayland display.
    pub fn new(config: SecProxyConfig, server_fd: &Rc<OwnedFd>) -> Result<Self, ProxyError> {
        let state = State::builder(Baseline::V2)
            .with_server_fd(server_fd)
            .build()?;
        Ok(Self { state, config })
    }

    /// Adds a client connection from an existing socket.
    ///
    /// The `socket` should be the proxy-side end of a `socketpair` or an accepted
    /// connection. The returned [`Client`]'s display handler is set up automatically.
    pub fn add_client(&self, socket: &Rc<OwnedFd>) -> Result<Rc<Client>, ProxyError> {
        let client = self.state.add_client(socket)?;
        client
            .display()
            .set_handler(globals::ClientWlDisplay::new(self.config));
        Ok(client)
    }

    /// Returns a file descriptor that can be polled (e.g. with epoll) to know when
    /// the state has work to do.
    ///
    /// Call [`SecProxy::before_poll`] before going to sleep on this fd, then
    /// [`SecProxy::dispatch_available`] when it becomes readable.
    pub fn poll_fd(&self) -> &Rc<OwnedFd> {
        self.state.poll_fd()
    }

    /// Flushes outgoing messages before polling [`SecProxy::poll_fd`].
    pub fn before_poll(&self) -> Result<(), ProxyError> {
        Ok(self.state.before_poll()?)
    }

    /// Performs a non-blocking dispatch of all currently available events.
    pub fn dispatch_available(&self) -> Result<bool, ProxyError> {
        Ok(self.state.dispatch_available()?)
    }

    /// Returns whether the state has been destroyed.
    pub fn is_destroyed(&self) -> bool {
        self.state.is_destroyed()
    }

    /// Destroys the state, unsetting all handlers and disconnecting all clients.
    pub fn destroy(&self) {
        self.state.destroy();
    }
}

/// Runs the proxy as a standalone server accepting connections on a `wayland-N`
/// socket in `XDG_RUNTIME_DIR`.
///
/// This creates a [`wl_proxy::simple::SimpleProxy`] internally and blocks
/// indefinitely. The `display_handler` factory is called for each new client.
///
/// Returns the display name (e.g. `wayland-1`) via the `SimpleProxy` handle given
/// to `on_ready` before entering the run loop.
pub fn run_standalone(
    config: SecProxyConfig,
    on_ready: impl FnOnce(&wl_proxy::simple::SimpleProxy),
) -> Result<(), ProxyError> {
    use wl_proxy::simple::SimpleProxy;

    let server = SimpleProxy::new(Baseline::V2).map_err(|e| {
        ProxyError::Io(std::io::Error::other(format!("could not create acceptor: {e}")))
    })?;
    on_ready(&server);
    let err = server.run(move || globals::ClientWlDisplay::new(config));
    Err(ProxyError::Io(std::io::Error::other(format!(
        "proxy exited: {err}"
    ))))
}
