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
    client::Client,
    state::{DrainedOutput, SecurityContextMetadata, State, StateError},
};

mod buffer;
mod client_buffer;
mod data_device;
mod deco;
mod globals;
mod output;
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
    /// An environment variable Unicode decoding error.
    EnvVar(&'static str),
}

impl fmt::Display for ProxyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::State(e) => write!(f, "wayland proxy state error: {e}"),
            Self::Io(e) => write!(f, "I/O error: {e}"),
            Self::EnvVar(e) => write!(f, "env var {e} decode error: bad unicode"),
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
#[derive(Debug, Clone)]
pub struct SecProxyConfig {
    /// The background color of the decorations.
    pub background: BgColor,
    /// The thickness of the decorations in pixels.
    pub thickness: u8,
    /// Hide host outputs and expose a single generic output instead.
    pub monitor_privacy: bool,
    /// Forward data devices between the guest and host.
    pub data_device: bool,
    /// Security domain name, such as a qube name in Qubes or a remote hostname.
    pub security_domain_name: Option<String>,
}

impl Default for SecProxyConfig {
    fn default() -> Self {
        Self {
            background: BgColor::default(),
            thickness: 4,
            monitor_privacy: true,
            data_device: false,
            security_domain_name: None,
        }
    }
}

fn getenv(key: &'static str) -> Result<Option<String>, ProxyError> {
    match std::env::var(key) {
        Ok(x) => Ok(Some(x)),
        Err(std::env::VarError::NotPresent) => Ok(None),
        Err(std::env::VarError::NotUnicode(_)) => Err(ProxyError::EnvVar(key)),
    }
}

impl SecProxyConfig {
    /// Reads the configuration from `WL_SECPROXY_*` environment variables,
    /// falling back to the defaults for variables that are not set.
    pub fn from_env() -> Result<Self, ProxyError> {
        let defaults = Self::default();
        let background = getenv("WL_SECPROXY_BACKGROUND")?
            .as_deref()
            .map(BgColor::from_hex)
            .transpose()?
            .unwrap_or(defaults.background);
        let thickness = getenv("WL_SECPROXY_THICKNESS")?
            .and_then(|x| x.parse::<u8>().ok())
            .unwrap_or(defaults.thickness);
        let monitor_privacy = getenv("WL_SECPROXY_MONITOR_PRIVACY")?.as_deref() != Some("0");
        let data_device = getenv("WL_SECPROXY_DATA_DEVICE")?.as_deref() == Some("1");
        let security_domain_name =
            getenv("WL_SECPROXY_SECURITY_DOMAIN_NAME")?.filter(|name| !name.is_empty());
        Ok(Self {
            background,
            thickness,
            monitor_privacy,
            data_device,
            security_domain_name,
        })
    }
}

pub const SECPROXY_ENV_HELP: &'static str = "\
\x20 WL_SECPROXY_BACKGROUND  Decoration color as #rrggbbaa (default: #8ff0a4fa)\n\
\x20 WL_SECPROXY_THICKNESS   Decoration border thickness in pixels (default: 4)\n\
\x20 WL_SECPROXY_MONITOR_PRIVACY  Hide host outputs and expose one fake output (1/0, default: 1)\n\
\x20 WL_SECPROXY_DATA_DEVICE  Forward data devices between guest and host (1/0, default: 0)\n\
\x20 WL_SECPROXY_SECURITY_DOMAIN_NAME  Security domain name such as a qube name in Qubes or a remote hostname\n\
";

fn security_context_metadata(config: &SecProxyConfig) -> SecurityContextMetadata {
    SecurityContextMetadata {
        sandbox_engine: "wl-secproxy".to_string(),
        app_id: config.security_domain_name.clone(),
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
        let state = State::builder()
            .with_server_fd(server_fd)
            .with_security_context(security_context_metadata(&config))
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
            .set_handler(globals::ClientWlDisplay::new(self.config.clone()));
        Ok(client)
    }

    /// Adds a virtual client connection with no underlying socket.
    ///
    /// Data is exchanged via [`VirtualClient::recvmsg`] and [`VirtualClient::sendmsg`]
    /// instead of a kernel socket. The returned [`VirtualClient`]'s display handler is
    /// set up automatically.
    pub fn add_virtual_client(&self) -> Result<VirtualClient, ProxyError> {
        let client = self.state.add_virtual_client()?;
        client
            .display()
            .set_handler(globals::ClientWlDisplay::new(self.config.clone()));
        Ok(VirtualClient {
            state: self.state.clone(),
            client,
        })
    }

    /// Returns a file descriptor that can be polled (e.g. with epoll) to know when
    /// the state has work to do.
    ///
    /// Call [`SecProxy::before_poll`] before going to sleep on this fd, then
    /// [`SecProxy::dispatch_available`] when it becomes readable.
    pub fn poll_fd(&self) -> std::os::fd::RawFd {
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

/// A virtual client connection to the proxy with no underlying socket.
///
/// This is used for in-process integration where the "client" is an untrusted
/// guest VM communicating over a virtio-gpu cross-domain channel instead of a
/// kernel socket. Data is fed in via [`VirtualClient::recvmsg`] and extracted
/// via [`VirtualClient::sendmsg`].
///
/// The type is `!Send` (it uses `Rc` internally); it must live on the same
/// thread as the [`SecProxy`] that created it.
pub struct VirtualClient {
    state: Rc<State>,
    client: Rc<Client>,
}

/// Maximum bytes of outgoing data buffered for a virtual client.
const MAX_BUFFERED_OUTPUT: usize = 1024 * 1024;

impl VirtualClient {
    fn check_buffered(&self) {
        if self.client.buffered_output_bytes() > MAX_BUFFERED_OUTPUT {
            util::fail_closed(
                self.client.display(),
                1,
                "client output buffer limit exceeded",
            );
        }
    }

    /// Receives wayland bytes + fds from the virtual client (guest → proxy).
    ///
    /// Parses and dispatches all complete messages synchronously. Outgoing
    /// messages to the compositor are flushed before returning.
    pub fn recvmsg(&self, data: &[u8], fds: Vec<OwnedFd>) -> Result<(), ProxyError> {
        self.check_buffered();
        self.state.feed_client_data(&self.client, data, fds)?;
        self.check_buffered();
        Ok(())
    }

    /// Sends pending wayland bytes + fds to the virtual client (proxy → guest).
    ///
    /// Returns `(bytes, fd_attachments)` where `fd_attachments` is a list of
    /// `(byte_offset, fds)` pairs with SCM_RIGHTS semantics: the fds at each
    /// offset are attached to the byte stream at that position.
    ///
    /// At most `max_bytes` of data is drained; the rest remains buffered for
    /// the next call.
    pub fn sendmsg(&self, max_bytes: usize) -> Result<DrainedOutput, ProxyError> {
        self.check_buffered();
        Ok(self.state.drain_client_output(&self.client, max_bytes)?)
    }
}

/// Runs the proxy as a standalone server accepting connections on a `wayland-N`
/// socket in `XDG_RUNTIME_DIR`.
///
/// This creates a [`wl_proxy::simple::SimpleProxy`] internally and blocks
/// indefinitely. The `display_handler` factory is called for each new client.
/// The configuration is read from the `WL_SECPROXY_*` environment variables,
/// see [`SecProxyConfig::from_env`].
///
/// Returns the display name (e.g. `wayland-1`) via the `SimpleProxy` handle given
/// to `on_ready` before entering the run loop.
pub fn run_standalone(
    config: SecProxyConfig,
    on_ready: impl FnOnce(&wl_proxy::simple::SimpleProxy),
) -> Result<(), ProxyError> {
    use wl_proxy::simple::SimpleProxy;

    let server = SimpleProxy::new_with_security_context(security_context_metadata(&config))
        .map_err(|e| {
            ProxyError::Io(std::io::Error::other(format!(
                "could not create acceptor: {e}"
            )))
        })?;
    on_ready(&server);
    let err = server.run(move || globals::ClientWlDisplay::new(config.clone()));
    Err(ProxyError::Io(std::io::Error::other(format!(
        "proxy exited: {err}"
    ))))
}
