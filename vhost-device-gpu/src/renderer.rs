// Rutabaga backend device
// Copyright 2019 The ChromiumOS Authors
// Copyright 2025 Red Hat Inc
// Copyright 2026 Invisible Things Lab
//
// SPDX-License-Identifier: Apache-2.0 or BSD-3-Clause

use std::{
    cell::Cell,
    cmp::min,
    collections::BTreeMap,
    env,
    ffi::c_void,
    os::fd::{AsFd as _, FromRawFd as _},
    path::PathBuf,
    sync::{Arc, Mutex},
};

use log::{debug, error, info, warn};
use rutabaga_gfx::{
    Rutabaga, RutabagaBuilder, RutabagaDescriptor, RutabagaFence, RutabagaFenceHandler,
    RutabagaHandle, RutabagaIntoRawDescriptor as _, RutabagaIovec, RutabagaPath,
    RUTABAGA_HANDLE_TYPE_MEM_DMABUF, RUTABAGA_HANDLE_TYPE_MEM_SHM, RUTABAGA_MAP_ACCESS_MASK,
    RUTABAGA_MAP_ACCESS_READ, RUTABAGA_MAP_ACCESS_RW, RUTABAGA_MAP_ACCESS_WRITE,
    RUTABAGA_MAP_CACHE_MASK, RUTABAGA_PATH_TYPE_GPU, RUTABAGA_PATH_TYPE_WAYLAND,
};
use vhost::vhost_user::{
    message::{VhostUserMMap, VhostUserMMapFlags},
    Backend, VhostUserFrontendReqHandler,
};
use vhost_user_backend::{VringRwLock, VringT as _};
use virtio_bindings::virtio_gpu::{
    virtio_gpu_shm_id_VIRTIO_GPU_SHM_ID_HOST_VISIBLE, VIRTIO_GPU_BLOB_FLAG_USE_SHAREABLE,
    VIRTIO_GPU_BLOB_MEM_GUEST, VIRTIO_GPU_BLOB_MEM_HOST3D,
};
use vm_memory::{
    mmap::GuestMemoryExportExt, volatile_memory::PtrGuardMut, GuestAddress,
    GuestMemoryBackend as _, GuestMemoryMmap,
};
use vmm_sys_util::eventfd::EventFd;

use crate::{
    gpu_types::{FenceDescriptor, FenceState, VirtioGpuRing},
    protocol::{
        GpuResponse::{self, *},
        GpuResponsePlaneInfo, VirtioGpuResult, VIRTIO_GPU_FLAG_INFO_RING_IDX,
    },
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

        let ring = match completed_fence.flags & VIRTIO_GPU_FLAG_INFO_RING_IDX {
            0 => VirtioGpuRing::Global,
            _ => VirtioGpuRing::ContextSpecific {
                ctx_id: completed_fence.ctx_id,
                ring_idx: completed_fence.ring_idx,
            },
        };

        let descs = std::mem::take(&mut fence_state.descs);
        let (completed, pending): (Vec<_>, Vec<_>) = descs
            .into_iter()
            .partition(|d| d.ring == ring && d.fence_id <= completed_fence.fence_id);
        fence_state.descs = pending;

        let mut notified = false;
        for d in &completed {
            debug!("XXX - found fence: desc_index={}", d.desc_index);
            if let Err(e) = queue_ctl.add_used(d.desc_index, d.len) {
                error!("fence completion add_used failed: {e}");
            } else {
                notified = true;
            }
        }
        if notified {
            if let Err(e) = queue_ctl.signal_used_queue() {
                error!("fence completion signal failed: {e}");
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
) -> std::result::Result<(Vec<RutabagaIovec>, Vec<PtrGuardMut>), ()> {
    if vecs
        .iter()
        .any(|&(addr, len)| mem.get_slice(addr, len).is_err())
    {
        return Err(());
    }

    let mut rutabaga_iovecs: Vec<RutabagaIovec> = Vec::new();
    let mut guards: Vec<PtrGuardMut> = Vec::new();
    for &(addr, len) in vecs {
        let slice = mem.get_slice(addr, len).unwrap();
        let guard = slice.ptr_guard_mut();
        rutabaga_iovecs.push(RutabagaIovec {
            base: guard.as_ptr().cast::<c_void>(),
            len,
        });
        guards.push(guard);
    }
    Ok((rutabaga_iovecs, guards))
}

struct VirtioGpuResource {
    #[allow(dead_code)]
    id: u32,
    size: u64,
    shmem_offset: Option<u64>,
    mem_guards: Vec<PtrGuardMut>, // no-op objects on KVM, but *very* real on Xen
    release_event: Cell<Option<EventFd>>,
}

pub struct Renderer {
    rutabaga: Rutabaga,
    backend: Option<Backend>,
    resources: BTreeMap<u32, VirtioGpuResource>,
    fence_state: Arc<Mutex<FenceState>>,
}

/// Discover rutabaga paths (Wayland socket, GPU device) based on environment and config.
pub fn rutabaga_paths(gpu_config: &GpuConfig) -> Vec<RutabagaPath> {
    let mut rutabaga_paths = Vec::new();

    if let Ok(path) = env::var("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .and_then(|x| env::var("WAYLAND_DISPLAY").map(|d| x.join(d)))
    {
        if path.exists() {
            info!("Using Wayland path: {path:?}");
            rutabaga_paths.push(RutabagaPath {
                path,
                path_type: RUTABAGA_PATH_TYPE_WAYLAND,
            });
        } else {
            warn!("Wayland socket '{path:?} does not exist or is not accessible");
        }
    } else {
        warn!("XDG_RUNTIME_DIR/WAYLAND_DISPLAY not found, Wayland will not work");
    }

    if let Some(path) = gpu_config.gpu_device() {
        if path.exists() {
            info!("Using explicit GPU path: {path:?}");
            rutabaga_paths.push(RutabagaPath {
                path: path.to_owned(),
                path_type: RUTABAGA_PATH_TYPE_GPU,
            });
        } else {
            warn!("Explicit GPU path '{path:?}' is not accessible, falling back to automatic GPU path");
        }
    } else {
        info!("Using automatic GPU path");
    }

    rutabaga_paths
}

impl Renderer {
    pub fn new(
        queue_ctl: &VringRwLock,
        gpu_config: &GpuConfig,
        proxy_factory: Option<rutabaga_gfx::WaylandProxyFactory>,
        backend: Option<Backend>,
    ) -> Self {
        let rutabaga_paths = rutabaga_paths(gpu_config);

        let fence_state = Arc::new(Mutex::new(FenceState::default()));
        let fence = create_fence_handler(queue_ctl.clone(), fence_state.clone());

        let rutabaga = RutabagaBuilder::new(gpu_config.capsets().bits(), fence)
            .set_default_component(rutabaga_gfx::RutabagaComponentType::CrossDomain)
            .set_rutabaga_paths(Some(rutabaga_paths))
            // Since vhost-user-gpu is out-of-process this is the only type of blob resource that
            // could work, so this is always enabled
            .set_use_shareable_ring_blob(true)
            .set_wayland_proxy_factory(proxy_factory)
            .build()
            .expect("Failed to build Rutabaga");

        Self {
            rutabaga,
            backend,
            resources: BTreeMap::new(),
            fence_state,
        }
    }

    pub fn unref_resource(&mut self, resource_id: u32) -> Result<Option<EventFd>, GpuResponse> {
        let resource = self
            .resources
            .remove(&resource_id)
            .ok_or(ErrInvalidResourceId)?;

        if let Err(e) = self.rutabaga.unref_resource(resource_id) {
            self.resources.insert(resource_id, resource); // rutabaga still holds it
            return Err(e.into());
        }
        Ok(resource.release_event.take())
    }

    pub fn attach_backing(
        &mut self,
        resource_id: u32,
        mem: &GuestMemoryMmap,
        vecs: Vec<(GuestAddress, usize)>,
    ) -> VirtioGpuResult {
        let resource = self
            .resources
            .get_mut(&resource_id)
            .ok_or(ErrInvalidResourceId)?;

        let (rutabaga_iovecs, guards) =
            sglist_to_rutabaga_iovecs(&vecs[..], mem).map_err(|_| ErrUnspec)?;
        self.rutabaga.attach_backing(resource_id, rutabaga_iovecs)?;

        resource.mem_guards = guards;
        Ok(OkNoData)
    }

    pub fn detach_backing(&mut self, resource_id: u32) -> VirtioGpuResult {
        let resource = self
            .resources
            .get_mut(&resource_id)
            .ok_or(ErrInvalidResourceId)?;

        self.rutabaga.detach_backing(resource_id)?;

        resource.mem_guards.clear();
        Ok(OkNoData)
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

        let mut fence_state = self.fence_state.lock().unwrap();
        fence_state
            .descs
            .retain(|d| d.ring.ctx_id() != Some(ctx_id));
        fence_state
            .completed_fences
            .retain(|ring, _| ring.ctx_id() != Some(ctx_id));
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
        let res = self.rutabaga.create_fence(rutabaga_fence);
        log::debug!(
            "create_fence fence={} ctx={} ring={} -> {:?}",
            rutabaga_fence.fence_id,
            rutabaga_fence.ctx_id,
            rutabaga_fence.ring_idx,
            res
        );
        res?;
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
            // into_raw_fd() returns a RawFd and makes sure SafeDescriptor::drop
            // doesn't run.
            unsafe { EventFd::from_raw_fd(fd.into_raw_fd()) }
        })
    }

    pub fn event_poll(&self) {
        self.rutabaga.event_poll();
    }

    pub fn force_ctx_0(&self) {
        self.rutabaga.force_ctx_0();
    }

    fn result_from_query(&mut self, resource_id: u32) -> GpuResponse {
        match self.rutabaga.resource3d_info(resource_id) {
            Ok(query) => {
                let mut plane_info = Vec::with_capacity(4);
                for plane_index in 0..4 {
                    plane_info.push(GpuResponsePlaneInfo {
                        stride: query.strides[plane_index],
                        offset: query.offsets[plane_index],
                    });
                }
                let format_modifier = query.modifier;
                OkResourcePlaneInfo {
                    format_modifier,
                    plane_info,
                }
            }
            Err(_) => OkNoData,
        }
    }

    #[allow(clippy::too_many_arguments)]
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
        if self.resources.contains_key(&resource_id) {
            return Err(ErrInvalidResourceId);
        }

        let mut rutabaga_iovecs = None;
        let mut guards = None;
        let mut handle = None;
        #[allow(unused_mut)]
        let mut release_event = None;

        if blob_mem == VIRTIO_GPU_BLOB_MEM_GUEST
            && blob_flags & VIRTIO_GPU_BLOB_FLAG_USE_SHAREABLE != 0
        {
            let dmabuf = mem.get_os_handle(&vecs).map_err(|_| ErrUnspec)?;
            #[cfg(feature = "xen")]
            let dmabuf_fd = {
                release_event = Some(dmabuf.get_release_eventfd().map_err(|_| ErrUnspec)?);
                dmabuf.into_buf()
            };
            #[cfg(not(feature = "xen"))]
            let dmabuf_fd = dmabuf;
            handle = Some(RutabagaHandle {
                os_handle: RutabagaDescriptor::from(dmabuf_fd),
                handle_type: RUTABAGA_HANDLE_TYPE_MEM_DMABUF,
            });
        } else if blob_mem != VIRTIO_GPU_BLOB_MEM_HOST3D {
            let (iovecs, gs) = sglist_to_rutabaga_iovecs(&vecs[..], mem).map_err(|_| ErrUnspec)?;
            rutabaga_iovecs = Some(iovecs);
            guards = Some(gs);
        }

        self.rutabaga.resource_create_blob(
            ctx_id,
            resource_id,
            rutabaga_gfx::ResourceCreateBlob {
                blob_mem,
                blob_flags,
                blob_id,
                size,
            },
            rutabaga_iovecs,
            handle,
        )?;

        let resource = VirtioGpuResource {
            id: resource_id,
            size,
            shmem_offset: None,
            mem_guards: guards.unwrap_or_default(),
            release_event: Cell::new(release_event),
        };

        self.resources.insert(resource_id, resource);
        Ok(self.result_from_query(resource_id))
    }

    pub fn resource_map_blob(&mut self, resource_id: u32, offset: u64) -> VirtioGpuResult {
        let Some(backend) = self.backend.as_ref() else {
            warn!("MAP_BLOB attempted with no SHMEM provided by frontend");
            return Err(ErrUnspec);
        };

        let resource = self
            .resources
            .get_mut(&resource_id)
            .ok_or(ErrInvalidResourceId)?;

        let map_info = self.rutabaga.map_info(resource_id).map_err(|_| ErrUnspec)?;

        let prot = match map_info & RUTABAGA_MAP_ACCESS_MASK {
            RUTABAGA_MAP_ACCESS_READ => VhostUserMMapFlags::empty(),
            RUTABAGA_MAP_ACCESS_WRITE | RUTABAGA_MAP_ACCESS_RW => VhostUserMMapFlags::WRITABLE,
            x => {
                warn!("unexpected access mode {x} for resource {resource_id}");
                return Err(ErrUnspec);
            }
        };

        let Ok(export) = self
            .rutabaga
            .export_blob(resource_id)
            .inspect_err(|e| warn!("export_blob for resource {resource_id}: {e:?}"))
        else {
            return Err(ErrUnspec);
        };

        match export.handle_type {
            RUTABAGA_HANDLE_TYPE_MEM_SHM | RUTABAGA_HANDLE_TYPE_MEM_DMABUF => {}
            x => {
                warn!("unexpected blob handle type {x} for resource {resource_id}");
                return Err(ErrUnspec);
            }
        }

        backend
            .shmem_map(
                &VhostUserMMap {
                    shmid: virtio_gpu_shm_id_VIRTIO_GPU_SHM_ID_HOST_VISIBLE as u8,
                    padding: Default::default(),
                    fd_offset: 0,
                    shm_offset: offset,
                    len: resource.size,
                    flags: prot.bits(),
                },
                &export.os_handle.as_fd(),
            )
            .map_err(|e| {
                error!("shmem_map resource {resource_id}: {e:?}");
                ErrUnspec
            })?;

        resource.shmem_offset = Some(offset);
        // Access flags not a part of the virtio-gpu spec.
        Ok(OkMapInfo {
            map_info: map_info & RUTABAGA_MAP_CACHE_MASK,
        })
    }

    pub fn resource_unmap_blob(&mut self, resource_id: u32) -> VirtioGpuResult {
        let Some(backend) = self.backend.as_ref() else {
            warn!("UNMAP_BLOB attempted with no SHMEM provided by frontend");
            return Err(ErrUnspec);
        };

        let resource = self
            .resources
            .get_mut(&resource_id)
            .ok_or(ErrInvalidResourceId)?;

        let Some(shm_offset) = resource.shmem_offset else {
            return Err(ErrInvalidParameter);
        };

        backend
            .shmem_unmap(&VhostUserMMap {
                shmid: virtio_gpu_shm_id_VIRTIO_GPU_SHM_ID_HOST_VISIBLE as u8,
                padding: Default::default(),
                fd_offset: 0,
                shm_offset,
                len: resource.size,
                flags: VhostUserMMapFlags::empty().bits(), // XXX: store used ones?
            })
            .map_err(|e| {
                error!("shmem_unmap resource {resource_id}: {e:?}");
                ErrUnspec
            })?;

        resource.shmem_offset = None;
        Ok(OkNoData)
    }

    pub fn resource_read_blob(
        &mut self,
        resource_id: u32,
        offset: u64,
        size: u64,
        max_size: usize,
    ) -> VirtioGpuResult {
        let resource = self
            .resources
            .get(&resource_id)
            .ok_or(ErrInvalidResourceId)?;
        let remaining = resource
            .size
            .checked_sub(offset)
            .ok_or(ErrInvalidParameter)?;
        let requested = if size == 0 {
            remaining
        } else {
            min(size, remaining)
        };
        let max_size = u64::try_from(max_size).map_err(|_| ErrInvalidParameter)?;
        let len = min(requested, max_size);

        if len == 0 {
            return Ok(OkBlobData(Vec::new()));
        }

        let len = usize::try_from(len).map_err(|_| ErrInvalidParameter)?;
        let handle = self.rutabaga.export_blob(resource_id)?;
        let mut data = vec![0; len];
        let read =
            rustix::io::pread(&handle.os_handle, &mut data, offset).map_err(|_| ErrUnspec)?;
        data.truncate(read);
        Ok(OkBlobData(data))
    }
}
