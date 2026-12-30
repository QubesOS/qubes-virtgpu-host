// Copyright 2026 Invisible Things Lab
//
// SPDX-License-Identifier: Apache-2.0 or BSD-3-Clause

use std::{
    fs::OpenOptions,
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
};

use landlock::{
    Access, AccessFs, BitFlags, CompatLevel, Compatible, PathBeneath, RestrictSelfAttr, Ruleset,
    RulesetAttr, RulesetCreated, RulesetCreatedAttr, RulesetError, ABI,
};
use log::info;
use thiserror::Error as ThisError;

use crate::{renderer::rutabaga_paths, GpuCapset, GpuConfig};

#[derive(Debug, ThisError)]
pub enum SandboxError {
    #[error("Landlock ruleset error: {0}")]
    Ruleset(#[from] RulesetError),
    #[error("Failed to open path '{0}' for landlock rule: {1}")]
    OpenPath(PathBuf, std::io::Error),
}

pub fn collect_sandbox_paths(config: &GpuConfig) -> SandboxPaths {
    let rutabaga_paths = rutabaga_paths(config);
    let capsets = config.capsets();

    let mut wayland_socket = None;
    let mut dri_device = None;

    for rp in &rutabaga_paths {
        match rp.path_type {
            rutabaga_gfx::RUTABAGA_PATH_TYPE_WAYLAND => {
                wayland_socket = Some(rp.path.clone());
            }
            rutabaga_gfx::RUTABAGA_PATH_TYPE_GPU => {
                dri_device = Some(rp.path.clone());
            }
            _ => {}
        }
    }

    let dri_dir_fallback = if capsets.contains(GpuCapset::DRM) && dri_device.is_none() {
        Some(PathBuf::from("/dev/dri"))
    } else {
        None
    };

    #[cfg(feature = "xen")]
    let hypervisor_dev = Some(PathBuf::from("/dev/xen/gntdev"));
    #[cfg(not(feature = "xen"))]
    let hypervisor_dev = Some(PathBuf::from("/dev/udmabuf"));

    SandboxPaths {
        wayland_socket,
        dri_device,
        dri_dir_fallback,
        hypervisor_dev,
    }
}

pub struct SandboxPaths {
    pub wayland_socket: Option<PathBuf>,
    pub dri_device: Option<PathBuf>,
    pub dri_dir_fallback: Option<PathBuf>,
    pub hypervisor_dev: Option<PathBuf>,
}

pub fn apply_sandbox(paths: &SandboxPaths) -> Result<(), SandboxError> {
    let abi = ABI::V8;
    let handled = AccessFs::from_all(abi);

    let mut created = Ruleset::default()
        .handle_access(handled)?
        .set_compatibility(CompatLevel::HardRequirement)
        .create()?;

    let dir_r = AccessFs::ReadFile | AccessFs::ReadDir;
    let rw = AccessFs::ReadFile | AccessFs::WriteFile;
    let dev_rw = rw | AccessFs::IoctlDev;
    let dir_dev_rw = dir_r | AccessFs::WriteFile | AccessFs::IoctlDev;

    created = add_path_rule(created, &PathBuf::from("/sys"), dir_r)?;

    if let Some(path) = &paths.wayland_socket {
        created = add_path_rule(created, path, rw)?;
    }

    if let Some(path) = &paths.dri_device {
        created = add_path_rule(created, path, dev_rw)?;
    }

    if let Some(path) = &paths.dri_dir_fallback {
        created = add_path_rule(created, path, dir_dev_rw)?;
    }

    if let Some(path) = &paths.hypervisor_dev {
        created = add_path_rule(created, path, dev_rw)?;
    }

    let status = created
        .no_new_privs(true)
        .all_threads(true)?
        .restrict_self()?;
    info!("Landlock sandbox applied: {status:?}");
    Ok(())
}

fn add_path_rule(
    ruleset: RulesetCreated,
    path: &Path,
    access: BitFlags<AccessFs>,
) -> Result<RulesetCreated, SandboxError> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_PATH)
        .open(path)
        .map_err(|e| SandboxError::OpenPath(path.to_owned(), e))?;
    let rule = PathBeneath::new(file, access);
    Ok(ruleset.add_rule(rule)?)
}
