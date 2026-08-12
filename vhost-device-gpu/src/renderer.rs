// Rutabaga backend device
// Copyright 2019 The ChromiumOS Authors
// Copyright 2025 Red Hat Inc
// Copyright 2026 Invisible Things Lab
//
// SPDX-License-Identifier: Apache-2.0 or BSD-3-Clause

use std::{
    collections::BTreeMap,
    env,
    ffi::c_void,
    os::fd::FromRawFd as _,
    path::PathBuf,
    sync::{Arc, Mutex},
};

use log::debug;
use rutabaga_gfx::{
    Rutabaga, RutabagaBuilder, RutabagaFence, RutabagaFenceHandler, RutabagaIntoRawDescriptor as _,
    RutabagaIovec, RutabagaPath, RUTABAGA_PATH_TYPE_WAYLAND,
};
use vhost::vhost_user::GpuBackend;
use vhost_user_backend::{VringRwLock, VringT as _};
use vm_memory::{GuestAddress, GuestMemoryBackend as _, GuestMemoryMmap};
use vmm_sys_util::eventfd::EventFd;

use crate::{
    gpu_types::{FenceDescriptor, FenceState, VirtioGpuRing},
    protocol::{GpuResponse::*, VirtioGpuResult, VIRTIO_GPU_FLAG_INFO_RING_IDX},
    GpuConfig,
};

fn create_fence_handler(
    queue_ctl: VringRwLock,
    fence_state: Arc<Mutex<FenceState>>,
) -> RutabagaFenceHandler {
    RutabagaFenceHandler::new(move |completed_fence: RutabagaFence| {
        debug!(
            "XXX - fence called: id={}, ring_idx={}",
            completed_fence.fence_id, completed_fence.ring_idx
        );

        let mut fence_state = fence_state.lock().unwrap();
        let mut i = 0;

        let ring = match completed_fence.flags & VIRTIO_GPU_FLAG_INFO_RING_IDX {
            0 => VirtioGpuRing::Global,
            _ => VirtioGpuRing::ContextSpecific {
                ctx_id: completed_fence.ctx_id,
                ring_idx: completed_fence.ring_idx,
            },
        };

        while i < fence_state.descs.len() {
            debug!("XXX - fence_id: {}", fence_state.descs[i].fence_id);
            if fence_state.descs[i].ring == ring
                && fence_state.descs[i].fence_id <= completed_fence.fence_id
            {
                let completed_desc = fence_state.descs.remove(i);
                debug!(
                    "XXX - found fence: desc_index={}",
                    completed_desc.desc_index
                );

                // XXX: libkrun doesn't fail as hard
                queue_ctl
                    .add_used(completed_desc.desc_index, completed_desc.len)
                    .unwrap();

                queue_ctl
                    .signal_used_queue()
                    .map_err(crate::device::Error::NotificationFailed)
                    .unwrap();
                debug!("Notification sent");
            } else {
                i += 1;
            }
        }

        // Update the last completed fence for this context.
        // Use max() to avoid a race where an out-of-order completion
        // (e.g., immediate-retire for fence N+1 followed by timeline
        // signal for fence N) would overwrite a higher fence_id with
        // a lower one, causing fence N+1 to be stuck forever.
        let entry = fence_state.completed_fences.entry(ring).or_insert(0);
        *entry = (*entry).max(completed_fence.fence_id);
    })
}

fn sglist_to_rutabaga_iovecs(
    vecs: &[(GuestAddress, usize)],
    mem: &GuestMemoryMmap,
) -> std::result::Result<Vec<RutabagaIovec>, ()> {
    if vecs
        .iter()
        .any(|&(addr, len)| mem.get_slice(addr, len).is_err())
    {
        return Err(());
    }

    let mut rutabaga_iovecs: Vec<RutabagaIovec> = Vec::new();
    for &(addr, len) in vecs {
        let slice = mem.get_slice(addr, len).unwrap();
        rutabaga_iovecs.push(RutabagaIovec {
            base: slice.ptr_guard_mut().as_ptr().cast::<c_void>(),
            len,
        });
    }
    Ok(rutabaga_iovecs)
}

#[derive(Copy, Clone)]
struct VirtioGpuResource {
    id: u32,
    size: u64,
    shmem_offset: Option<u64>,
}

pub struct Renderer {
    rutabaga: Rutabaga,
    resources: BTreeMap<u32, VirtioGpuResource>,
    fence_state: Arc<Mutex<FenceState>>,
}

impl Renderer {
    pub fn new(
        queue_ctl: &VringRwLock,
        gpu_config: &GpuConfig,
        _gpu_backend: Option<GpuBackend>, // horrible name, this means *DISPLAY* scanout backend, to pass virtual monitor output to
    ) -> Self {
        // TODO: more paths, more configurability

        let xdg_runtime_dir = match env::var("XDG_RUNTIME_DIR") {
            Ok(dir) => dir,
            Err(_) => "/run/user/1000".to_string(),
        };
        let wayland_display = match env::var("WAYLAND_DISPLAY") {
            Ok(display) => display,
            Err(_) => "wayland-0".to_string(),
        };
        let path = PathBuf::from(format!("{xdg_runtime_dir}/{wayland_display}"));

        #[allow(unused_mut)]
        let mut rutabaga_paths: Vec<RutabagaPath> = vec![RutabagaPath {
            path,
            path_type: RUTABAGA_PATH_TYPE_WAYLAND,
        }];

        let fence_state = Arc::new(Mutex::new(FenceState::default()));
        let fence = create_fence_handler(queue_ctl.clone(), fence_state.clone());

        let rutabaga = RutabagaBuilder::new(gpu_config.capsets().bits(), fence)
            .set_default_component(rutabaga_gfx::RutabagaComponentType::VirglRenderer)
            .set_rutabaga_paths(Some(rutabaga_paths))
            .set_use_egl(gpu_config.flags().use_egl)
            .set_use_gles(gpu_config.flags().use_gles)
            .set_use_surfaceless(gpu_config.flags().use_surfaceless)
            // Since vhost-user-gpu is out-of-process this is the only type of blob resource that
            // could work, so this is always enabled
            .set_use_external_blob(true)
            // Only works with Venus
            .set_use_render_server(false)
            .build()
            .expect("Failed to build Rutabaga");

        Self {
            rutabaga,
            resources: BTreeMap::new(),
            fence_state,
        }
    }

    pub fn unref_resource(&mut self, resource_id: u32) -> VirtioGpuResult {
        let _resource = self
            .resources
            .remove(&resource_id)
            .ok_or(ErrInvalidResourceId)?;

        // XXX
        // if resource.rutabaga_external_mapping {
        self.rutabaga.unmap(resource_id)?;
        // }

        self.rutabaga.unref_resource(resource_id)?;
        Ok(OkNoData)
    }

    pub fn attach_backing(
        &mut self,
        resource_id: u32,
        mem: &GuestMemoryMmap,
        vecs: Vec<(GuestAddress, usize)>,
    ) -> VirtioGpuResult {
        let rutabaga_iovecs = sglist_to_rutabaga_iovecs(&vecs[..], mem).map_err(|_| ErrUnspec)?;
        self.rutabaga.attach_backing(resource_id, rutabaga_iovecs)?;
        Ok(OkNoData)
    }

    pub fn detach_backing(&mut self, resource_id: u32) -> VirtioGpuResult {
        self.rutabaga.detach_backing(resource_id)?;
        Ok(OkNoData)
    }

    pub fn resource_assign_uuid(&self, resource_id: u32) -> VirtioGpuResult {
        if !self.resources.contains_key(&resource_id) {
            return Err(ErrInvalidResourceId);
        }

        // XXX: copied from libkrun.. is this used?

        // TODO(stevensd): use real uuids once the virtio wayland protocol is updated to
        // handle more than 32 bits. For now, the virtwl driver knows that the uuid is
        // actually just the resource id.
        let mut uuid: [u8; 16] = [0; 16];
        for (idx, byte) in resource_id.to_be_bytes().iter().enumerate() {
            uuid[12 + idx] = *byte;
        }
        Ok(OkResourceUuid { uuid })
    }

    pub fn get_capset_info(&self, index: u32) -> VirtioGpuResult {
        let (capset_id, version, size) = self.rutabaga.get_capset_info(index)?;
        Ok(OkCapsetInfo {
            capset_id,
            version,
            size,
        })
    }

    pub fn get_capset(&self, capset_id: u32, version: u32) -> VirtioGpuResult {
        let capset = self.rutabaga.get_capset(capset_id, version)?;
        Ok(OkCapset(capset))
    }

    pub fn create_context(
        &mut self,
        ctx_id: u32,
        context_init: u32,
        context_name: Option<&str>,
    ) -> VirtioGpuResult {
        self.rutabaga
            .create_context(ctx_id, context_init, context_name)?;
        Ok(OkNoData)
    }

    pub fn destroy_context(&mut self, ctx_id: u32) -> VirtioGpuResult {
        self.rutabaga.destroy_context(ctx_id)?;
        Ok(OkNoData)
    }

    pub fn context_attach_resource(&mut self, ctx_id: u32, resource_id: u32) -> VirtioGpuResult {
        self.rutabaga.context_attach_resource(ctx_id, resource_id)?;
        Ok(OkNoData)
    }

    pub fn context_detach_resource(&mut self, ctx_id: u32, resource_id: u32) -> VirtioGpuResult {
        self.rutabaga.context_detach_resource(ctx_id, resource_id)?;
        Ok(OkNoData)
    }

    pub fn submit_command(
        &mut self,
        ctx_id: u32,
        commands: &mut [u8],
        fence_ids: &[u64],
    ) -> VirtioGpuResult {
        self.rutabaga.submit_command(ctx_id, commands, fence_ids)?;
        Ok(OkNoData)
    }

    pub fn create_fence(&mut self, rutabaga_fence: RutabagaFence) -> VirtioGpuResult {
        self.rutabaga.create_fence(rutabaga_fence)?;
        Ok(OkNoData)
    }

    pub fn process_fence(
        &mut self,
        ring: VirtioGpuRing,
        fence_id: u64,
        desc_index: u16,
        len: u32,
    ) -> bool {
        // In case the fence is signaled immediately after creation, don't add a return
        // FenceDescriptor.
        let mut fence_state = self.fence_state.lock().unwrap();
        if fence_id > *fence_state.completed_fences.get(&ring).unwrap_or(&0) {
            fence_state.descs.push(FenceDescriptor {
                ring,
                fence_id,
                desc_index,
                len,
            });

            false
        } else {
            true
        }
    }

    pub fn get_event_poll_fd(&self) -> Option<EventFd> {
        self.rutabaga.poll_descriptor().map(|fd| {
            // SAFETY: Safe, the fd should be valid, because Rutabaga guarantees it.
            // into_raw_descriptor() returns a RawFd and makes sure SafeDescriptor::drop
            // doesn't run.
            unsafe { EventFd::from_raw_fd(fd.into_raw_descriptor()) }
        })
    }

    pub fn event_poll(&self) {
        self.rutabaga.event_poll();
    }

    pub fn force_ctx_0(&self) {
        self.rutabaga.force_ctx_0();
    }

    pub fn resource_create_blob(
        &mut self,
        ctx_id: u32,
        resource_id: u32,
        blob_id: u64,
        size: u64,
        blob_mem: u32,
        blob_flags: u32,
        vecs: Vec<(GuestAddress, usize)>,
        mem: &GuestMemoryMmap,
    ) -> VirtioGpuResult {
        todo!();
    }

    pub fn resource_map_blob(&mut self, resource_id: u32, offset: u64) -> VirtioGpuResult {
        todo!();
    }

    pub fn resource_unmap_blob(&mut self, resource_id: u32) -> VirtioGpuResult {
        todo!();
    }
}
