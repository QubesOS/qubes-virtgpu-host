// VIRTIO GPU Emulation via vhost-user
//
// Copyright 2024 Red Hat Inc
// Copyright 2026 Invisible Things Lab
//
// SPDX-License-Identifier: Apache-2.0 or BSD-3-Clause

use std::{path::PathBuf, process::exit, rc::Rc, str::FromStr, sync::Arc};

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

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
#[repr(u64)]
pub enum CapsetName {
    /// Cross-domain UNIX sockets for Wayland et al
    CrossDomain = GpuCapset::CROSS_DOMAIN.bits(),

    /// GPU native contexts (vDRM)
    Drm = GpuCapset::DRM.bits(),
}

impl FromStr for CapsetName {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "cross-domain" => Ok(Self::CrossDomain),
            "drm" => Ok(Self::Drm),
            _ => Err(format!(
                "unknown capset {s:?}, expected cross-domain or drm"
            )),
        }
    }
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

#[derive(Debug)]
pub struct GpuArgs {
    /// vhost-user Unix domain socket.
    pub socket_path: PathBuf,

    /// Comma separated list of enabled capsets
    pub capset: Option<Vec<CapsetName>>,

    pub flags: GpuFlagsArgs,
}

#[derive(Debug)]
pub struct GpuFlagsArgs {
    /// GPU device path (e.g., /dev/dri/renderD128)
    pub gpu_device: Option<PathBuf>,

    /// Disable sandboxing
    pub no_sandbox: bool,

    /// Disable the Wayland security proxy and connect directly to the compositor
    pub no_proxy: bool,
}

fn print_usage() {
    eprintln!(
        "Usage: qubes-virtgpu-host --socket-path SOCKET [OPTIONS]\n\
         \n\
         Options:\n\
         \x20 -s, --socket-path SOCKET  vhost-user Unix domain socket\n\
         \x20 -c, --capset LIST         Comma separated list of enabled capsets (cross-domain, drm)\n\
         \x20     --gpu-device PATH     GPU device path (e.g. /dev/dri/renderD128)\n\
         \x20     --no-sandbox          Disable sandboxing\n\
         \x20     --no-proxy            Disable the Wayland security proxy and connect directly to the compositor\n\
         \x20 -h, --help                Print this help
         \n\
         Wayland proxy configuration is read from the environment:\n{}\
         ",
         wl_secproxy::SECPROXY_ENV_HELP
    );
}

fn take_value(
    args: &mut impl Iterator<Item = String>,
    flag: &str,
    inline: Option<&str>,
) -> Result<String, String> {
    match inline {
        Some(value) => Ok(value.to_string()),
        None => args
            .next()
            .ok_or_else(|| format!("{flag} requires a value")),
    }
}

fn parse_args() -> Result<GpuArgs, String> {
    let mut socket_path = None;
    let mut capset = None;
    let mut gpu_device = None;
    let mut no_sandbox = false;
    let mut no_proxy = false;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let (flag, inline) = match arg.split_once('=') {
            Some((flag, value)) if flag.starts_with("--") => (flag, Some(value)),
            _ => (arg.as_str(), None),
        };
        match flag {
            "-h" | "--help" => {
                print_usage();
                exit(0);
            }
            "-s" | "--socket-path" => {
                socket_path = Some(PathBuf::from(take_value(&mut args, flag, inline)?));
            }
            "-c" | "--capset" => {
                let value = take_value(&mut args, flag, inline)?;
                capset = Some(value.split(',').map(str::parse).collect::<Result<_, _>>()?);
            }
            "--gpu-device" => {
                gpu_device = Some(PathBuf::from(take_value(&mut args, flag, inline)?));
            }
            "--no-sandbox" => no_sandbox = true,
            "--no-proxy" => no_proxy = true,
            _ => return Err(format!("unknown argument: {arg:?}")),
        }
    }

    Ok(GpuArgs {
        socket_path: socket_path.ok_or("missing required --socket-path")?,
        capset,
        flags: GpuFlagsArgs {
            gpu_device,
            no_sandbox,
            no_proxy,
        },
    })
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
        Some(Arc::new(move |path: &std::path::Path| {
            let config = wl_secproxy::SecProxyConfig::from_env().map_err(|e| e.to_string())?;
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

    let args = match parse_args() {
        Ok(args) => args,
        Err(e) => {
            eprintln!("error: {e}");
            print_usage();
            exit(1);
        }
    };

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
