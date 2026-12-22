// VIRTIO GPU Emulation via vhost-user
//
// Copyright 2024 Red Hat Inc
// Copyright 2026 Invisible Things Lab
//
// SPDX-License-Identifier: Apache-2.0 or BSD-3-Clause

use std::{path::PathBuf, process::exit, rc::Rc, sync::Arc};

use clap::{Parser, ValueEnum};
use log::{error, info, warn};
use qubes_virtgpu_host::{
    device::VhostUserGpuBackend,
    sandbox::{apply_sandbox, collect_sandbox_paths},
    GpuCapset, GpuConfig, GpuConfigBuilder, GpuConfigError,
};
use rutabaga_gfx::WaylandProxyFactory;
use vhost::vhost_user::Listener;
use vhost_user_backend::VhostUserDaemon;
use vm_memory::{GuestMemoryAtomic, GuestMemoryMmap};

#[derive(ValueEnum, Debug, Copy, Clone, Eq, PartialEq)]
#[repr(u64)]
pub enum CapsetName {
    /// Cross-domain UNIX sockets for Wayland et al
    CrossDomain = GpuCapset::CROSS_DOMAIN.bits(),

    /// GPU native contexts (vDRM)
    Drm = GpuCapset::DRM.bits(),
}

impl From<CapsetName> for GpuCapset {
    fn from(capset_name: CapsetName) -> GpuCapset {
        GpuCapset::from_bits(capset_name as u64)
            .expect("Internal error: CapsetName enum is incorrectly defined")
    }
}

pub fn capset_names_into_capset(capset_names: impl IntoIterator<Item = CapsetName>) -> GpuCapset {
    capset_names
        .into_iter()
        .map(CapsetName::into)
        .fold(GpuCapset::empty(), GpuCapset::union)
}

#[derive(Parser, Debug)]
#[clap(author, version, about, long_about = None)]
pub struct GpuArgs {
    /// vhost-user Unix domain socket.
    #[clap(short, long, value_name = "SOCKET")]
    pub socket_path: PathBuf,

    /// Comma separated list of enabled capsets
    #[clap(short, long, value_delimiter = ',')]
    pub capset: Option<Vec<CapsetName>>,

    #[clap(flatten)]
    pub flags: GpuFlagsArgs,
}

#[derive(Parser, Debug)]
#[allow(clippy::struct_excessive_bools)]
pub struct GpuFlagsArgs {
    /// GPU device path (e.g., /dev/dri/renderD128)
    #[clap(long, value_name = "PATH")]
    pub gpu_device: Option<PathBuf>,

    /// Disable sandboxing
    #[clap(long)]
    pub no_sandbox: bool,

    /// Disable the Wayland security proxy and connect directly to the compositor
    #[clap(long)]
    pub no_proxy: bool,

    /// Decoration background color as #rrggbbaa (default: #8ff0a4fa)
    #[clap(long, value_name = "COLOR")]
    pub background: Option<String>,

    /// Decoration border thickness in pixels (default: 4)
    #[clap(long, value_name = "N")]
    pub thickness: Option<u8>,
}

pub fn config_from_args(
    args: GpuArgs,
) -> Result<(PathBuf, GpuConfig, bool, Option<WaylandProxyFactory>), GpuConfigError> {
    let gpu_device = args.flags.gpu_device.clone();
    let no_sandbox = args.flags.no_sandbox;

    let capset = args.capset.map(capset_names_into_capset);
    let mut builder = GpuConfigBuilder::default();

    if let Some(capset) = capset {
        builder = builder.set_capset(capset);
    }

    if let Some(gpu_device) = gpu_device {
        builder = builder.set_gpu_device(gpu_device);
    }

    let factory: Option<WaylandProxyFactory> = if args.flags.no_proxy {
        None
    } else {
        let defaults = wl_secproxy::SecProxyConfig::default();
        let background = match args.flags.background {
            Some(ref hex) => wl_secproxy::BgColor::from_hex(hex)
                .map_err(|e| GpuConfigError::InvalidProxyConfig(e.to_string()))?,
            None => defaults.background,
        };
        let config = wl_secproxy::SecProxyConfig {
            background,
            thickness: args.flags.thickness.unwrap_or(defaults.thickness),
        };
        Some(Arc::new(move |path: &std::path::Path| {
            let socket = rustix::net::socket_with(
                rustix::net::AddressFamily::UNIX,
                rustix::net::SocketType::STREAM,
                rustix::net::SocketFlags::CLOEXEC,
                None,
            )
            .map_err(|e| e.to_string())?;
            let addr = rustix::net::SocketAddrUnix::new(path).map_err(|e| e.to_string())?;
            rustix::net::connect(&socket, &addr).map_err(|e| e.to_string())?;
            let proxy =
                wl_secproxy::SecProxy::new(config, &Rc::new(socket)).map_err(|e| e.to_string())?;
            let client = proxy.add_virtual_client().map_err(|e| e.to_string())?;
            Ok((proxy, client))
        }))
    };

    let config = builder.build()?;
    Ok((args.socket_path, config, no_sandbox, factory))
}

pub fn main() {
    env_logger::init();

    let args = GpuArgs::parse();

    let (socket_path, config, no_sandbox, proxy_factory) = match config_from_args(args) {
        Ok(config) => config,
        Err(e) => {
            error!("{e}");
            exit(1);
        }
    };

    let sandbox_paths = if no_sandbox {
        None
    } else {
        Some(collect_sandbox_paths(&config))
    };

    info!("Starting backend");
    let backend = match VhostUserGpuBackend::new(config, proxy_factory) {
        Ok(b) => b,
        Err(e) => {
            error!("Could not create backend: {e}");
            exit(1);
        }
    };

    let mut daemon = match VhostUserDaemon::new(
        "qubes-virtgpu-host".to_string(),
        backend.clone(),
        GuestMemoryAtomic::new(GuestMemoryMmap::new()),
    ) {
        Ok(d) => d,
        Err(e) => {
            error!("Could not create daemon: {e}");
            exit(1);
        }
    };

    backend.set_epoll_handler(&daemon.get_epoll_handlers());

    let mut listener = match Listener::new(&socket_path, true) {
        Ok(l) => l,
        Err(e) => {
            error!("Could not create listener: {e}");
            exit(1);
        }
    };

    if let Some(paths) = sandbox_paths {
        if let Err(e) = apply_sandbox(&paths) {
            error!("Could not apply sandbox: {e}");
            exit(1);
        }
    } else {
        warn!("Running WITHOUT sandboxing!!");
    }

    if let Err(e) = daemon.start(&mut listener).and_then(|_| daemon.wait()) {
        error!("Serve failed: {e}");
        exit(1);
    }
}
