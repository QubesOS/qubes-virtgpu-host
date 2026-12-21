// Copyright 2026 Magma-GPU project
// SPDX-License-Identifier: MIT

use std::collections::BTreeMap as Map;
use std::mem::size_of;
use std::sync::Arc;
use std::sync::Mutex;

use magma_gpu::util::Error as MagmaGpuError;
use magma_gpu::util::Handle as MagmaGpuHandle;
use magma_gpu::util::Tube;
use zerocopy::IntoBytes;

use crate::cross_domain::atomic_memory_sentinel_manager::AtomicMemorySentinelManager;
use crate::cross_domain::context::CrossDomainContext;
use crate::cross_domain::cross_domain_protocol::CrossDomainCapabilities;
use crate::RutabagaHandle;
use crate::resource::RutabagaResource;
use crate::rutabaga_core::RutabagaComponent;
use crate::rutabaga_core::RutabagaContext;
use crate::rutabaga_utils::ResourceCreateBlob;
use crate::rutabaga_utils::RutabagaComponentType;
use crate::rutabaga_utils::RutabagaFence;
use crate::rutabaga_utils::RutabagaFenceHandler;
use crate::rutabaga_utils::RutabagaImportData;
use crate::rutabaga_utils::RutabagaIovec;
use crate::rutabaga_utils::RutabagaPath;
use crate::rutabaga_utils::RutabagaResult;
use crate::rutabaga_utils::RUTABAGA_BLOB_FLAG_USE_MAPPABLE;
use crate::rutabaga_utils::RUTABAGA_BLOB_MEM_GUEST;
use crate::rutabaga_utils::RUTABAGA_BLOB_MEM_HOST3D;
use crate::rutabaga_utils::RUTABAGA_IMPORT_FLAG_RESOURCE_EXISTS;
use crate::rutabaga_utils::RUTABAGA_MAP_ACCESS_RW;
use crate::rutabaga_utils::RUTABAGA_MAP_CACHE_CACHED;

/// The CrossDomain component contains a list of paths that the guest may connect to and the
/// ability to allocate memory.
pub struct CrossDomain {
    paths: Option<Vec<RutabagaPath>>,
    fence_handler: RutabagaFenceHandler,
    internal_sockets: Arc<Mutex<Map<u128, Tube>>>,
    use_shareable_ring_blob: bool,
}

impl CrossDomain {
    /// Initializes the cross-domain component by taking the the rutabaga paths (if any).
    pub fn init(
        paths: Option<Vec<RutabagaPath>>,
        fence_handler: RutabagaFenceHandler,
        use_shareable_ring_blob: bool,
    ) -> RutabagaResult<Box<dyn RutabagaComponent>> {
        Ok(Box::new(CrossDomain {
            paths,
            fence_handler,
            internal_sockets: Arc::new(Mutex::new(Map::new())),
            use_shareable_ring_blob,
        }))
    }
}

impl RutabagaComponent for CrossDomain {
    fn get_capset_info(&self, _capset_id: u32) -> (u32, u32) {
        (0u32, size_of::<CrossDomainCapabilities>() as u32)
    }

    fn get_capset(&self, _capset_id: u32, _version: u32) -> Vec<u8> {
        let mut caps: CrossDomainCapabilities = Default::default();
        if let Some(ref paths) = self.paths {
            for path in paths {
                caps.supported_channels |= 1 << path.path_type;
            }
        }

        caps.use_shareable_ring_blob = u32::from(self.use_shareable_ring_blob);

        // Version 1 supports all commands up to and including CROSS_DOMAIN_CMD_WRITE.
        caps.version = 1;
        caps.as_bytes().to_vec()
    }

    fn create_blob(
        &mut self,
        _ctx_id: u32,
        resource_id: u32,
        resource_create_blob: ResourceCreateBlob,
        iovec_opt: Option<Vec<RutabagaIovec>>,
        _handle_opt: Option<RutabagaHandle>,
    ) -> RutabagaResult<RutabagaResource> {
        if resource_create_blob.blob_mem != RUTABAGA_BLOB_MEM_GUEST
            && resource_create_blob.blob_flags != RUTABAGA_BLOB_FLAG_USE_MAPPABLE
        {
            return Err(MagmaGpuError::WithContext("expected only guest memory blobs").into());
        }

        Ok(RutabagaResource {
            resource_id,
            handle: None,
            blob_mem: resource_create_blob.blob_mem,
            blob_flags: resource_create_blob.blob_flags,
            map_info: None,
            plane_info: None,
            backing_iovecs: iovec_opt,
            component_mask: 1 << (RutabagaComponentType::CrossDomain as u8),
            size: resource_create_blob.size,
            mapping: None,
        })
    }

    fn create_context(
        &self,
        _ctx_id: u32,
        _context_init: u32,
        _context_name: Option<&str>,
        fence_handler: RutabagaFenceHandler,
    ) -> RutabagaResult<Box<dyn RutabagaContext>> {
        Ok(Box::new(CrossDomainContext {
            paths: self.paths.clone(),
            state: None,
            context_resources: Arc::new(Mutex::new(Default::default())),
            item_state: Arc::new(Mutex::new(Default::default())),
            sentinel_manager: Arc::new(Mutex::new(AtomicMemorySentinelManager::new())),
            fence_handler,
            internal_sockets: self.internal_sockets.clone(),
            worker_thread: None,
            resample_evt: None,
            kill_evt: None,
        }))
    }

    // With "drm/virtio: Conditionally allocate virtio_gpu_fence" in the kernel, global fences for
    // cross-domain aren't created.  However, that change is projected to land in the v6.6 kernel.
    // For older kernels, signal the fence immediately on creation.
    fn create_fence(&mut self, fence: RutabagaFence) -> RutabagaResult<()> {
        self.fence_handler.call(fence);
        Ok(())
    }

    fn import(
        &self,
        resource_id: u32,
        import_handle: RutabagaHandle,
        import_data: RutabagaImportData,
    ) -> RutabagaResult<Option<RutabagaResource>> {
        if (import_data.flags & RUTABAGA_IMPORT_FLAG_RESOURCE_EXISTS) != 0 {
            return Ok(None);
        }

        let mesa_handle = import_handle;

        Ok(Some(RutabagaResource {
            resource_id,
            handle: Some(Arc::new(mesa_handle)),
            blob_mem: RUTABAGA_BLOB_MEM_HOST3D,
            blob_flags: RUTABAGA_BLOB_FLAG_USE_MAPPABLE,
            map_info: Some(RUTABAGA_MAP_CACHE_CACHED | RUTABAGA_MAP_ACCESS_RW),
            plane_info: None,
            backing_iovecs: None,
            component_mask: 1 << (RutabagaComponentType::CrossDomain as u8),
            size: import_data.size,
            mapping: None,
        }))
    }
}
