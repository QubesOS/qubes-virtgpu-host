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
pub mod gpu_types;
pub mod protocol;
pub mod renderer;

use std::{
    fmt::{Display, Formatter},
    path::{Path, PathBuf},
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
    gpu_device: Option<PathBuf>,
}

#[derive(Debug, Default)]
pub struct GpuConfigBuilder {
    capset: Option<GpuCapset>,
    gpu_device: Option<PathBuf>,
}

impl GpuConfigBuilder {
    pub fn set_capset(mut self, capset: GpuCapset) -> Self {
        self.capset = Some(capset);
        self
    }

    pub fn set_gpu_device(mut self, gpu_device: PathBuf) -> Self {
        self.gpu_device = Some(gpu_device);
        self
    }

    pub fn build(self) -> Result<GpuConfig, GpuConfigError> {
        Ok(GpuConfig {
            capset: self.capset.unwrap_or(GpuCapset::CROSS_DOMAIN),
            gpu_device: self.gpu_device,
        })
    }
}

#[derive(Debug, ThisError)]
pub enum GpuConfigError {
    #[error("Failed to open GPU device '{0}': {1}")]
    InvalidGpuDevice(PathBuf, std::io::Error),
}

impl GpuConfig {
    pub const fn capsets(&self) -> GpuCapset {
        self.capset
    }

    pub fn gpu_device(&self) -> Option<&Path> {
        self.gpu_device.as_deref()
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
        "qubes-virtgpu-host".to_string(),
        backend.clone(),
        GuestMemoryAtomic::new(GuestMemoryMmap::new()),
    )
    .map_err(StartError::CouldNotCreateDaemon)?;

    backend.set_epoll_handler(&daemon.get_epoll_handlers());

    daemon.serve(socket_path).map_err(StartError::ServeFailed)?;
    Ok(())
}
