// Copyright 2024 Red Hat Inc
// Copyright 2026 Invisible Things Lab
//
// SPDX-License-Identifier: Apache-2.0 or BSD-3-Clause

#![allow(
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    clippy::cloned_ref_to_slice_refs,
    clippy::must_use_candidate
)]

pub mod device;
pub mod protocol;
pub mod backend;
// Module for the common renderer trait
pub mod gpu_types;
pub mod renderer;
#[cfg(test)]
pub(crate) mod testutils;

use std::{
    fmt::{Display, Formatter}, fs::OpenOptions, os::{fd::OwnedFd, unix::fs::OpenOptionsExt as _}, path::{Path, PathBuf},
};

use bitflags::bitflags;
use log::info;
use rutabaga_gfx::{RUTABAGA_CAPSET_CROSS_DOMAIN, RUTABAGA_CAPSET_DRM};
use thiserror::Error as ThisError;
use vhost_user_backend::VhostUserDaemon;
use vm_memory::{GuestMemoryAtomic, GuestMemoryMmap};

use crate::device::VhostUserGpuBackend;

bitflags! {
    /// A bitmask for representing supported gpu capability sets.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct GpuCapset: u64 {
        const CROSS_DOMAIN = 1 << RUTABAGA_CAPSET_CROSS_DOMAIN as u64;
        const DRM = 1 << RUTABAGA_CAPSET_DRM as u64;

        const ALL_CAPSETS = Self::CROSS_DOMAIN.bits() | Self::DRM.bits();
    }
}

impl Display for GpuCapset {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        if self.is_empty() {
            return write!(f, "none");
        }

        let mut first = true;
        #[allow(unused_assignments)]
        for capset in self.iter() {
            if !first {
                write!(f, ", ")?;
            }
            first = false;

            match capset {
                Self::CROSS_DOMAIN => write!(f, "cross-domain")?,
                Self::DRM => write!(f, "drm")?,
                _ => panic!("Unknown capset {:#x}", self.bits()),
            }
        }

        Ok(())
    }
}

impl GpuCapset {
    /// Return the number of enabled capsets
    pub const fn num_capsets(self) -> u32 {
        self.bits().count_ones()
    }
}

#[derive(Debug)]
/// This structure holds the configuration for the GPU backend
pub struct GpuConfig {
    capset: GpuCapset,
    flags: GpuFlags,
    gpu_device_fd: Option<OwnedFd>,
}

#[derive(Debug, Default)]
pub struct GpuConfigBuilder {
    capset: Option<GpuCapset>,
    flags: Option<GpuFlags>,
    gpu_device: Option<PathBuf>,
}

impl GpuConfigBuilder {
    pub fn set_capset(mut self, capset: GpuCapset) -> Self {
        self.capset = Some(capset);
        self
    }

    pub fn set_flags(mut self, flags: GpuFlags) -> Self {
        self.flags = Some(flags);
        self
    }

    pub fn set_gpu_device(mut self, gpu_device: PathBuf) -> Self {
        self.gpu_device = Some(gpu_device);
        self
    }

    pub fn build(self) -> Result<GpuConfig, GpuConfigError> {
        let flags = self.flags.unwrap_or_default();
        let capset = self.capset.unwrap_or(GpuCapset::CROSS_DOMAIN);


        let gpu_device_fd = if let Some(gpu_device) = self.gpu_device {
            // Open DRM device with the same flags virglrenderer uses for GBM:
            // - O_NOCTTY: Don't make this the controlling terminal
            // - O_NONBLOCK: Non-blocking I/O (required for DRM ioctls)
            // This fd will be duplicated and passed to virglrenderer via get_drm_fd
            // callback
            let fd = OpenOptions::new()
                .read(true)
                .write(true)
                .custom_flags(libc::O_NOCTTY | libc::O_NONBLOCK)
                .open(&gpu_device)
                .map(Into::into)
                .map_err(|e| GpuConfigError::InvalidGpuDevice(gpu_device, e))?;
            Some(fd)
        } else {
            None
        };

        Ok(GpuConfig {
            capset,
            flags,
            gpu_device_fd,
        })
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct GpuFlags {
    pub use_egl: bool,
    pub use_glx: bool,
    pub use_gles: bool,
    pub use_surfaceless: bool,
    pub headless: bool,
}

impl GpuFlags {
    // `const` version of `default()`
    pub const fn new_default() -> Self {
        Self {
            use_egl: true,
            use_glx: false,
            use_gles: true,
            use_surfaceless: true,
            headless: false,
        }
    }
}

impl Default for GpuFlags {
    fn default() -> Self {
        Self::new_default()
    }
}

#[derive(Debug, ThisError)]
pub enum GpuConfigError {
    #[error("Requested gfxstream-gles capset, but gles is disabled")]
    GlesRequiredByGfxstream,
    #[error("GPU device can only be specified when using virglrenderer mode")]
    GpuDeviceNotSupportedByMode,
    #[error("Failed to open GPU device '{0}': {1}")]
    InvalidGpuDevice(PathBuf, std::io::Error),
}

impl GpuConfig {
    pub const fn capsets(&self) -> GpuCapset {
        self.capset
    }

    pub const fn flags(&self) -> &GpuFlags {
        &self.flags
    }

    pub fn gpu_device_fd(&self) -> Option<&OwnedFd> {
        self.gpu_device_fd.as_ref()
    }
}

#[derive(Debug, ThisError)]
pub enum StartError {
    #[error("Could not create backend: {0}")]
    CouldNotCreateBackend(device::Error),
    #[error("Could not create daemon: {0}")]
    CouldNotCreateDaemon(vhost_user_backend::Error),
    #[error("Fatal error: {0}")]
    ServeFailed(vhost_user_backend::Error),
}

pub fn start_backend(socket_path: &Path, config: GpuConfig) -> Result<(), StartError> {
    info!("Starting backend");
    let backend = VhostUserGpuBackend::new(config).map_err(StartError::CouldNotCreateBackend)?;

    let mut daemon = VhostUserDaemon::new(
        "vhost-device-gpu-backend".to_string(),
        backend.clone(),
        GuestMemoryAtomic::new(GuestMemoryMmap::new()),
    )
    .map_err(StartError::CouldNotCreateDaemon)?;

    backend.set_epoll_handler(&daemon.get_epoll_handlers());

    daemon.serve(socket_path).map_err(StartError::ServeFailed)?;
    Ok(())
}
