// Null backend
// Copyright 2025 Red Hat Inc
//
// SPDX-License-Identifier: Apache-2.0 or BSD-3-Clause

use log::trace;
use rutabaga_gfx::RutabagaFence;
use vhost::vhost_user::GpuBackend;
use vm_memory::{GuestAddress, GuestMemoryMmap};
use vmm_sys_util::eventfd::EventFd;

use crate::{
    gpu_types::VirtioGpuRing,
    protocol::{GpuResponse, VirtioGpuResult},
    renderer::Renderer,
    GpuConfig,
};

pub struct NullAdapter {
    _gpu_backend: Option<GpuBackend>,
}

impl NullAdapter {
    pub fn new(
        _queue_ctl: &vhost_user_backend::VringRwLock,
        _config: &GpuConfig,
        gpu_backend: Option<GpuBackend>,
    ) -> Self {
        trace!("NullAdapter created");
        Self {
            _gpu_backend: gpu_backend,
        }
    }
}

impl Renderer for NullAdapter {
    fn unref_resource(&mut self, _resource_id: u32) -> VirtioGpuResult {
        trace!("NullAdapter::unref_resource - no-op");
        Ok(GpuResponse::OkNoData)
    }

    fn attach_backing(
        &mut self,
        _resource_id: u32,
        _mem: &GuestMemoryMmap,
        _vecs: Vec<(GuestAddress, usize)>,
    ) -> VirtioGpuResult {
        trace!("NullAdapter::attach_backing - no-op");
        Ok(GpuResponse::OkNoData)
    }

    fn detach_backing(&mut self, _resource_id: u32) -> VirtioGpuResult {
        trace!("NullAdapter::detach_backing - no-op");
        Ok(GpuResponse::OkNoData)
    }

    fn resource_assign_uuid(&self, _resource_id: u32) -> VirtioGpuResult {
        trace!("NullAdapter::resource_assign_uuid - returning zero UUID");
        Ok(GpuResponse::OkResourceUuid { uuid: [0u8; 16] })
    }

    fn get_capset_info(&self, _capset_index: u32) -> VirtioGpuResult {
        trace!("NullAdapter::get_capset_info - no capsets");
        Ok(GpuResponse::OkNoData)
    }

    fn get_capset(&self, _capset_id: u32, _capset_version: u32) -> VirtioGpuResult {
        trace!("NullAdapter::get_capset - no capsets");
        Ok(GpuResponse::OkNoData)
    }

    fn create_context(
        &mut self,
        _ctx_id: u32,
        _context_init: u32,
        _context_name: Option<&str>,
    ) -> VirtioGpuResult {
        trace!("NullAdapter::create_context - no-op");
        Ok(GpuResponse::OkNoData)
    }

    fn destroy_context(&mut self, _ctx_id: u32) -> VirtioGpuResult {
        trace!("NullAdapter::destroy_context - no-op");
        Ok(GpuResponse::OkNoData)
    }

    fn context_attach_resource(&mut self, _ctx_id: u32, _resource_id: u32) -> VirtioGpuResult {
        trace!("NullAdapter::context_attach_resource - no-op");
        Ok(GpuResponse::OkNoData)
    }

    fn context_detach_resource(&mut self, _ctx_id: u32, _resource_id: u32) -> VirtioGpuResult {
        trace!("NullAdapter::context_detach_resource - no-op");
        Ok(GpuResponse::OkNoData)
    }

    fn submit_command(
        &mut self,
        _ctx_id: u32,
        _commands: &mut [u8],
        _fence_ids: &[u64],
    ) -> VirtioGpuResult {
        trace!("NullAdapter::submit_command - no-op");
        Ok(GpuResponse::OkNoData)
    }

    fn create_fence(&mut self, _rutabaga_fence: RutabagaFence) -> VirtioGpuResult {
        trace!("NullAdapter::create_fence - no-op");
        Ok(GpuResponse::OkNoData)
    }

    fn process_fence(
        &mut self,
        _ring: VirtioGpuRing,
        _fence_id: u64,
        _desc_index: u16,
        _len: u32,
    ) -> bool {
        trace!("NullAdapter::process_fence - no-op");
        true
    }

    fn get_event_poll_fd(&self) -> Option<EventFd> {
        trace!("NullAdapter::get_event_poll_fd - no-op");
        None
    }

    fn event_poll(&self) {
        trace!("NullAdapter::event_poll - no-op");
    }

    fn force_ctx_0(&self) {
        trace!("NullAdapter::force_ctx_0 - no-op");
    }

    fn resource_create_blob(
        &mut self,
        _ctx_id: u32,
        _resource_id: u32,
        _blob_id: u64,
        _size: u64,
        _blob_mem: u32,
        _blob_flags: u32,
    ) -> VirtioGpuResult {
        trace!("NullAdapter::resource_create_blob - no-op");
        Ok(GpuResponse::OkNoData)
    }

    fn resource_map_blob(&mut self, _resource_id: u32, _offset: u64) -> VirtioGpuResult {
        trace!("NullAdapter::resource_map_blob - no-op");
        Ok(GpuResponse::OkNoData)
    }

    fn resource_unmap_blob(&mut self, _resource_id: u32) -> VirtioGpuResult {
        trace!("NullAdapter::resource_unmap_blob - no-op");
        Ok(GpuResponse::OkNoData)
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::net::UnixStream;

    use vhost_user_backend::{VringRwLock, VringT};
    use vm_memory::{GuestAddress, GuestMemoryAtomic, GuestMemoryMmap};

    use super::*;
    use crate::{GpuConfigBuilder, GpuFlags};

    fn create_null_adapter() -> NullAdapter {
        let (_, backend) = UnixStream::pair().unwrap();
        let gpu_backend = GpuBackend::from_stream(backend);
        let mem = GuestMemoryAtomic::new(
            GuestMemoryMmap::<()>::from_ranges(&[(GuestAddress(0), 0x1000)]).unwrap(),
        );
        let vring = VringRwLock::new(mem, 0x100).unwrap();
        let config = GpuConfigBuilder::default()
            .set_flags(GpuFlags::default())
            .build()
            .unwrap();

        NullAdapter::new(&vring, &config, Some(gpu_backend))
    }

    #[test]
    fn test_null_adapter_creation() {
        // Verify that NullAdapter can be successfully created
        let _adapter = create_null_adapter();
    }

    #[test]
    fn test_null_adapter_context_operations() {
        let mut adapter = create_null_adapter();

        // Verify context creation succeeds
        let result = adapter.create_context(1, 0, Some("test"));
        assert!(matches!(result, Ok(GpuResponse::OkNoData)));

        // Verify attaching a resource to a context succeeds
        let result = adapter.context_attach_resource(1, 1);
        assert!(matches!(result, Ok(GpuResponse::OkNoData)));

        // Verify detaching a resource from a context succeeds
        let result = adapter.context_detach_resource(1, 1);
        assert!(matches!(result, Ok(GpuResponse::OkNoData)));

        // Verify context destruction succeeds
        let result = adapter.destroy_context(1);
        assert!(matches!(result, Ok(GpuResponse::OkNoData)));
    }

    #[test]
    fn test_null_adapter_capset_operations() {
        let adapter = create_null_adapter();

        // Verify getting capset info returns success (null backend has no capsets)
        let result = adapter.get_capset_info(0);
        assert!(matches!(result, Ok(GpuResponse::OkNoData)));

        // Verify getting capset returns success (null backend has no capsets)
        let result = adapter.get_capset(0, 0);
        assert!(matches!(result, Ok(GpuResponse::OkNoData)));
    }

    #[test]
    fn test_null_adapter_command_operations() {
        let mut adapter = create_null_adapter();
        let mut commands = vec![0u8; 64];

        // Verify submitting commands succeeds
        let result = adapter.submit_command(1, &mut commands, &[]);
        assert!(matches!(result, Ok(GpuResponse::OkNoData)));
    }

    #[test]
    fn test_null_adapter_fence_operations() {
        let mut adapter = create_null_adapter();
        let fence = RutabagaFence {
            flags: 0,
            fence_id: 1,
            ctx_id: 0,
            ring_idx: 0,
        };

        // Verify creating a fence succeeds
        let result = adapter.create_fence(fence);
        assert!(matches!(result, Ok(GpuResponse::OkNoData)));

        // Verify processing fence returns true (fence is immediately ready in null
        // backend)
        let ready = adapter.process_fence(VirtioGpuRing::Global, 1, 0, 0);
        assert!(ready);
    }

    #[test]
    fn test_null_adapter_blob_operations() {
        let mut adapter = create_null_adapter();

        // Verify blob resource creation succeeds
        let result = adapter.resource_create_blob(0, 1, 1, 4096, 0, 0);
        assert!(matches!(result, Ok(GpuResponse::OkNoData)));

        // Verify mapping blob resource succeeds
        let result = adapter.resource_map_blob(1, 0);
        assert!(matches!(result, Ok(GpuResponse::OkNoData)));

        // Verify unmapping blob resource succeeds
        let result = adapter.resource_unmap_blob(1);
        assert!(matches!(result, Ok(GpuResponse::OkNoData)));
    }

    #[test]
    fn test_null_adapter_misc_operations() {
        let adapter = create_null_adapter();

        // Verify assigning UUID to resource succeeds with zero UUID
        let result = adapter.resource_assign_uuid(1);
        match result {
            Ok(GpuResponse::OkResourceUuid { uuid }) => {
                assert_eq!(uuid, [0u8; 16], "Null adapter should return zero UUID");
            }
            _ => panic!("Expected OkResourceUuid"),
        }

        // Verify no event poll fd is provided (null backend has no events)
        let event_fd = adapter.get_event_poll_fd();
        assert!(event_fd.is_none());

        // Verify event polling and force_ctx_0 don't panic (they're no-ops)
        adapter.event_poll();
        adapter.force_ctx_0();
    }
}
