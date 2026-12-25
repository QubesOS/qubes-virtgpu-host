// vhost device Gpu
//
// Copyright 2024 RedHat
// Copyright 2026 Invisible Things Lab
//
// SPDX-License-Identifier: Apache-2.0 or BSD-3-Clause

/// Helper macro to manage the thread-local lazy initialization of GPU adapters.
///
/// This macro ensures that a GPU backend is instantiated only once per thread
/// when the first event arrives (`lazy initialization`).
macro_rules! handle_adapter {
    ($adapter_type:ty, $tls_name:ident, $new_adapter:expr, $self:expr, $device_event:expr, $vrings:expr) => {{
        thread_local! {
            static $tls_name: RefCell<Option<$adapter_type>> = const { RefCell::new(None) };
        }

        let mut event_poll_fd = None;

        $tls_name.with_borrow_mut(|maybe_renderer| {
            let renderer = match maybe_renderer {
                Some(renderer) => renderer,
                None => {
                    // Pass $vrings to the call
                    let (control_vring, backend) = $self.extract_backend_and_vring($vrings);

                    let renderer = $new_adapter(control_vring, backend)?;

                    event_poll_fd = renderer.get_event_poll_fd();
                    maybe_renderer.insert(renderer)
                }
            };

            // Pass $device_event, renderer, and $vrings to the call
            $self.handle_event($device_event, renderer, $vrings)
        })?;

        Ok(event_poll_fd)
    }};
}

use std::{
    cell::RefCell,
    collections::HashMap,
    io::{self, Result as IoResult},
    mem::size_of,
    os::fd::{AsRawFd, RawFd},
    sync::{self, Arc, Mutex},
};

use log::{debug, error, info, trace, warn};
use rutabaga_gfx::RutabagaFence;
use thiserror::Error as ThisError;
use vhost::vhost_user::{
    message::{VhostUserProtocolFeatures, VhostUserShMemConfig, VhostUserVirtioFeatures},
    Backend,
};
use vhost_user_backend::{VhostUserBackend, VringEpollHandler, VringRwLock, VringT};
use virtio_bindings::{
    bindings::{
        virtio_config::{VIRTIO_F_NOTIFY_ON_EMPTY, VIRTIO_F_RING_RESET, VIRTIO_F_VERSION_1},
        virtio_ring::{VIRTIO_RING_F_EVENT_IDX, VIRTIO_RING_F_INDIRECT_DESC},
    },
    virtio_gpu::{VIRTIO_GPU_F_CONTEXT_INIT, VIRTIO_GPU_F_RESOURCE_BLOB, VIRTIO_GPU_F_VIRGL},
};
use virtio_queue::{QueueOwnedT, Reader, Writer};
use vm_memory::{ByteValued, GuestAddressSpace, GuestMemoryAtomic, GuestMemoryMmap, Le32};
use vmm_sys_util::{
    epoll::EventSet,
    event::{new_event_consumer_and_notifier, EventConsumer, EventFlag, EventNotifier},
    eventfd::EventFd,
};

use crate::{
    gpu_types::VirtioGpuRing,
    protocol::{
        virtio_gpu_ctrl_hdr, virtio_gpu_ctx_create, virtio_gpu_resource_create_blob,
        virtio_gpu_resp_blob_data, GpuCommand, GpuCommandDecodeError,
        GpuResponse::{ErrUnspec, OkNoData},
        GpuResponseEncodeError, VirtioGpuConfig, VirtioGpuResult, CONTROL_QUEUE, CURSOR_QUEUE,
        NUM_QUEUES, POLL_EVENT, QUEUE_SIZE, VIRTIO_GPU_FLAG_FENCE, VIRTIO_GPU_FLAG_INFO_RING_IDX,
        VIRTIO_GPU_F_BLOB_ALIGNMENT,
    },
    renderer::Renderer,
    GpuConfig,
};

const VIRTIO_GPU_F_BLOB_CTX_ID_FIX: u32 = 6; // Not upstreamed yet
const VIRTIO_GPU_F_GUEST_SHAREABLE: u32 = 7; // Not upstreamed yet
const VIRTIO_GPU_F_QUBES_BLOB_READ: u32 = 26; // Not upstreamed

type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, ThisError)]
pub enum Error {
    #[error("Failed to handle event, didn't match EPOLLIN")]
    HandleEventNotEpollIn,
    #[error("Failed to handle unknown event")]
    HandleEventUnknown,
    #[error("Descriptor read failed")]
    DescriptorReadFailed,
    #[error("Descriptor write failed")]
    DescriptorWriteFailed,
    #[error("Invalid command type {0}")]
    InvalidCommandType(u32),
    #[error("Failed to send used queue notification: {0}")]
    NotificationFailed(io::Error),
    #[error("Failed to create new EventFd")]
    EventFdFailed,
    #[error("Failed to create an iterator over a descriptor chain: {0}")]
    CreateIteratorDescChain(virtio_queue::Error),
    #[error("Failed to create descriptor chain Reader: {0}")]
    CreateReader(virtio_queue::Error),
    #[error("Failed to create descriptor chain Writer: {0}")]
    CreateWriter(virtio_queue::Error),
    #[error("Failed to enable/disable notifications: {0}")]
    ToggleNotifications(virtio_queue::Error),
    #[error("Failed to decode gpu command: {0}")]
    GpuCommandDecode(GpuCommandDecodeError),
    #[error("Failed to encode gpu response: {0}")]
    GpuResponseEncode(GpuResponseEncodeError),
    #[error("Failed add used chain to queue: {0}")]
    QueueAddUsed(virtio_queue::Error),
    #[error("Epoll handler not available: {0}")]
    EpollHandler(String),
    #[error("Failed register epoll listener: {0}")]
    RegisterEpollListener(io::Error),
    #[error("Failed to create backend")]
    BackendCreationFailed,
}

impl From<Error> for io::Error {
    fn from(e: Error) -> Self {
        Self::other(e)
    }
}

#[derive(Debug)]
struct DelayedFreeEntry {
    head_index: u16,
    response_len: u32,
    _event_fd: EventFd,
}

struct VhostUserGpuBackendInner {
    virtio_cfg: VirtioGpuConfig,
    event_idx_enabled: bool,
    backend: Option<Backend>,
    exit_consumer: EventConsumer,
    exit_notifier: EventNotifier,
    mem: Option<GuestMemoryAtomic<GuestMemoryMmap>>,
    gpu_config: GpuConfig,
    proxy_factory: Option<rutabaga_gfx::WaylandProxyFactory>,
    acked_features: u64,

    delayed_frees: RefCell<HashMap<u32, DelayedFreeEntry>>,
    extra_eventfd_queue: RefCell<Vec<RawFd>>,
}

pub struct VhostUserGpuBackend {
    inner: Mutex<VhostUserGpuBackendInner>,
    // this uses sync::Weak to avoid a reference cycle
    epoll_handler: Mutex<sync::Weak<VringEpollHandler<Arc<Self>>>>,
    poll_event_fd: Mutex<Option<EventFd>>,
}

impl VhostUserGpuBackend {
    pub fn new(
        gpu_config: GpuConfig,
        proxy_factory: Option<rutabaga_gfx::WaylandProxyFactory>,
    ) -> Result<Arc<Self>> {
        info!("GpuBackend using capsets: {}", gpu_config.capsets());
        let (exit_consumer, exit_notifier) = new_event_consumer_and_notifier(EventFlag::NONBLOCK)
            .map_err(|_| Error::EventFdFailed)?;

        let inner = VhostUserGpuBackendInner {
            virtio_cfg: VirtioGpuConfig {
                events_read: 0.into(),
                events_clear: 0.into(),
                num_scanouts: Le32::from(0),
                num_capsets: Le32::from(gpu_config.capsets().num_capsets()),
                // SAFETY: sysconf(_SC_PAGESIZE) is always safe and returns the page size.
                blob_alignment: Le32::from(unsafe { libc::sysconf(libc::_SC_PAGESIZE) } as u32),
            },
            event_idx_enabled: false,
            backend: None,
            exit_consumer,
            exit_notifier,
            mem: None,
            gpu_config,
            proxy_factory,
            acked_features: 0x0,
            delayed_frees: RefCell::new(HashMap::new()),
            extra_eventfd_queue: RefCell::new(Vec::new()),
        };

        Ok(Arc::new(Self {
            inner: Mutex::new(inner),
            epoll_handler: Mutex::new(sync::Weak::new()),
            poll_event_fd: Mutex::new(None),
        }))
    }

    pub fn set_epoll_handler(&self, epoll_handlers: &[Arc<VringEpollHandler<Arc<Self>>>]) {
        // We only expect 1 thread to which we want to register all handlers
        assert_eq!(
            epoll_handlers.len(),
            1,
            "Expected exactly one epoll handler"
        );

        // Acquire the lock. Panics if poisoned because the state is invalid in that
        // case, and recovery would not make sense in this context.
        let mut handler = self.epoll_handler.lock().unwrap();
        *handler = Arc::downgrade(&epoll_handlers[0]);
    }
}

impl VhostUserGpuBackendInner {
    fn process_gpu_command(
        renderer: &mut Renderer,
        mem: &GuestMemoryMmap,
        hdr: virtio_gpu_ctrl_hdr,
        cmd: GpuCommand,
        _acked_features: u64,
        max_read_size: usize,
        async_free: &mut Option<EventFd>,
    ) -> VirtioGpuResult {
        renderer.force_ctx_0();
        debug!("process_gpu_command: {cmd:?}");
        match cmd {
            GpuCommand::GetDisplayInfo => {
                warn!("virtio_gpu: GpuCommand::GetDisplayInfo unimplemented");
                Err(ErrUnspec)
            }
            GpuCommand::GetEdid(_) => {
                warn!("virtio_gpu: GpuCommand::GetEdid unimplemented");
                Err(ErrUnspec)
            }
            GpuCommand::ResourceCreate2d(_) => {
                warn!("virtio_gpu: GpuCommand::ResourceCreate2d unimplemented");
                Err(ErrUnspec)
            }
            GpuCommand::ResourceUnref(req) => {
                *async_free = renderer.unref_resource(req.resource_id.into())?;
                Ok(OkNoData)
            }
            GpuCommand::SetScanout(_) => {
                warn!("virtio_gpu: GpuCommand::SetScanout unimplemented");
                Err(ErrUnspec)
            }
            GpuCommand::ResourceFlush(_) => {
                warn!("virtio_gpu: GpuCommand::ResourceFlush unimplemented");
                Err(ErrUnspec)
            }
            GpuCommand::TransferToHost2d(_) => {
                warn!("virtio_gpu: GpuCommand::TransferToHost2d unimplemented");
                Err(ErrUnspec)
            }
            GpuCommand::ResourceAttachBacking(req, iovecs) => {
                renderer.attach_backing(req.resource_id.into(), mem, iovecs)
            }
            GpuCommand::ResourceDetachBacking(req) => {
                renderer.detach_backing(req.resource_id.into())
            }
            GpuCommand::UpdateCursor(_) => {
                warn!("virtio_gpu: GpuCommand::UpdateCursor unimplemented");
                Err(ErrUnspec)
            }
            GpuCommand::MoveCursor(_) => {
                warn!("virtio_gpu: GpuCommand::MoveCursor unimplemented");
                Err(ErrUnspec)
            }
            GpuCommand::ResourceAssignUuid(_) => {
                warn!("virtio_gpu: GpuCommand::ResourceAssignUuid unimplemented");
                Err(ErrUnspec)
            }
            GpuCommand::GetCapsetInfo(req) => renderer.get_capset_info(req.capset_index.into()),
            GpuCommand::GetCapset(req) => {
                renderer.get_capset(req.capset_id.into(), req.capset_version.into())
            }
            GpuCommand::CtxCreate(req) => Self::handle_ctx_create(renderer, hdr, req),
            GpuCommand::CtxDestroy(_) => renderer.destroy_context(hdr.ctx_id.into()),
            GpuCommand::CtxAttachResource(req) => {
                renderer.context_attach_resource(hdr.ctx_id.into(), req.resource_id.into())
            }
            GpuCommand::CtxDetachResource(req) => {
                renderer.context_detach_resource(hdr.ctx_id.into(), req.resource_id.into())
            }
            GpuCommand::ResourceCreate3d(_) => {
                warn!("virtio_gpu: GpuCommand::ResourceCreate3d unimplemented");
                Err(ErrUnspec)
            }
            GpuCommand::TransferToHost3d(_) => {
                warn!("virtio_gpu: GpuCommand::TransferToHost3d unimplemented");
                Err(ErrUnspec)
            }
            GpuCommand::TransferFromHost3d(_) => {
                warn!("virtio_gpu: GpuCommand::TransferFromHost3d unimplemented");
                Err(ErrUnspec)
            }
            GpuCommand::CmdSubmit3d {
                fence_ids,
                mut cmd_data,
            } => renderer.submit_command(hdr.ctx_id.into(), &mut cmd_data, &fence_ids),
            GpuCommand::ResourceCreateBlob(req, iovecs) => {
                Self::handle_resource_create_blob(renderer, hdr.ctx_id.into(), req, iovecs, mem)
            }
            GpuCommand::SetScanoutBlob(_) => {
                warn!("virtio_gpu: GpuCommand::SetScanoutBlob unimplemented");
                Err(ErrUnspec)
            }
            GpuCommand::ResourceMapBlob(req) => {
                renderer.resource_map_blob(req.resource_id.into(), req.offset.into())
            }
            GpuCommand::ResourceUnmapBlob(req) => {
                renderer.resource_unmap_blob(req.resource_id.into())
            }
            GpuCommand::ResourceReadBlob(req) => renderer.resource_read_blob(
                req.resource_id.into(),
                req.offset.into(),
                req.size.into(),
                max_read_size,
            ),
        }
    }

    fn handle_ctx_create(
        renderer: &mut Renderer,
        hdr: virtio_gpu_ctrl_hdr,
        req: virtio_gpu_ctx_create,
    ) -> VirtioGpuResult {
        let context_name = req.get_debug_name();
        renderer.create_context(
            hdr.ctx_id.into(),
            req.context_init.into(),
            Some(&context_name),
        )
    }

    fn handle_resource_create_blob(
        renderer: &mut Renderer,
        ctx_id: u32,
        req: virtio_gpu_resource_create_blob,
        vecs: Vec<(vm_memory::GuestAddress, usize)>,
        mem: &GuestMemoryMmap,
    ) -> VirtioGpuResult {
        renderer.resource_create_blob(
            ctx_id,
            req.resource_id.into(),
            req.blob_id.into(),
            req.size.into(),
            req.blob_mem.into(),
            req.blob_flags.into(),
            vecs,
            mem,
        )
    }

    fn process_queue_chain(
        &self,
        renderer: &mut Renderer,
        vring: &VringRwLock,
        head_index: u16,
        reader: &mut Reader,
        writer: &mut Writer,
        signal_used_queue: &mut bool,
    ) -> Result<()> {
        let mut response = ErrUnspec;
        let mem = self.mem.as_ref().unwrap().memory().into_inner();
        let mut async_free = None;

        let ctrl_hdr = match GpuCommand::decode(reader) {
            Ok((ctrl_hdr, gpu_cmd)) => {
                let cmd_name = gpu_cmd.command_name();
                let response_result = Self::process_gpu_command(
                    renderer,
                    &mem,
                    ctrl_hdr,
                    gpu_cmd,
                    self.acked_features,
                    writer
                        .available_bytes()
                        .saturating_sub(size_of::<virtio_gpu_resp_blob_data>()),
                    &mut async_free,
                );
                // Unwrap the response from inside Result and log information
                response = match response_result {
                    Ok(response) => response,
                    Err(response) => {
                        warn!("GpuCommand {cmd_name} failed: {response:?}");
                        response
                    }
                };
                Some(ctrl_hdr)
            }
            Err(e) => {
                error!("Failed to decode GpuCommand: {e}");
                None
            }
        };

        if writer.available_bytes() == 0 {
            debug!("Command does not have descriptors for a response");
            vring.add_used(head_index, 0).map_err(Error::QueueAddUsed)?;
            *signal_used_queue = true;
            return Ok(());
        }

        let mut fence_id = 0;
        let mut ctx_id = 0;
        let mut flags = 0;
        let mut ring_idx = 0;

        if let Some(ctrl_hdr) = ctrl_hdr {
            if <Le32 as Into<u32>>::into(ctrl_hdr.flags) & VIRTIO_GPU_FLAG_FENCE != 0 {
                flags = ctrl_hdr.flags.into();
                fence_id = ctrl_hdr.fence_id.into();
                ctx_id = ctrl_hdr.ctx_id.into();
                ring_idx = ctrl_hdr.ring_idx;

                let fence = RutabagaFence {
                    flags,
                    fence_id,
                    ctx_id,
                    ring_idx,
                };
                if let Err(fence_response) = renderer.create_fence(fence) {
                    error!(
                        "Failed to create fence: fence_id: {fence_id} fence_response: \
                         {fence_response}"
                    );
                    response = fence_response;
                }
            }
        }

        debug!("decoded cmd head={head_index} flags={:#x} fence={fence_id} ctx={ctx_id} ring_idx={ring_idx} decode_ok={}",
             ctrl_hdr.map(|h| u32::from(h.flags)).unwrap_or_default(), ctrl_hdr.is_some());

        // Prepare the response now, even if it is going to wait until
        // fence is complete.
        let response_len = response
            .encode(flags, fence_id, ctx_id, ring_idx, writer)
            .map_err(Error::GpuResponseEncode)?;

        if flags & VIRTIO_GPU_FLAG_FENCE != 0 && async_free.is_some() {
            warn!("fenced async free");
        }

        let add_to_queue =
            if flags & VIRTIO_GPU_FLAG_FENCE != 0 && response.is_ok() && async_free.is_none() {
                let ring = match flags & VIRTIO_GPU_FLAG_INFO_RING_IDX {
                    0 => VirtioGpuRing::Global,
                    _ => VirtioGpuRing::ContextSpecific { ctx_id, ring_idx },
                };
                debug!("Trying to process_fence for the command");
                renderer.process_fence(ring, fence_id, head_index, response_len)
            } else {
                true
            };

        if let Some(event_fd) = async_free {
            trace!("eventfd event {event_fd:?}");
            self.extra_eventfd_queue
                .borrow_mut()
                .push(event_fd.as_raw_fd());
            self.delayed_frees.borrow_mut().insert(
                event_fd.as_raw_fd() as u32,
                DelayedFreeEntry {
                    head_index,
                    response_len,
                    _event_fd: event_fd,
                },
            );
        } else if add_to_queue {
            vring
                .add_used(head_index, response_len)
                .map_err(Error::QueueAddUsed)?;
            trace!("add_used {response_len} bytes");
            *signal_used_queue = true;
        }
        Ok(())
    }

    /// Process the requests in the vring and dispatch replies
    fn process_queue(&self, renderer: &mut Renderer, vring: &VringRwLock) -> Result<()> {
        let mem = self.mem.as_ref().unwrap().memory().into_inner();
        let desc_chains: Vec<_> = vring
            .get_mut()
            .get_queue_mut()
            .iter(mem.clone())
            .map_err(Error::CreateIteratorDescChain)?
            .collect();

        let mut signal_used_queue = false;
        for desc_chain in desc_chains {
            let head_index = desc_chain.head_index();
            let mut reader = desc_chain
                .clone()
                .reader(&mem)
                .map_err(Error::CreateReader)?;
            let mut writer = desc_chain.writer(&mem).map_err(Error::CreateWriter)?;

            self.process_queue_chain(
                renderer,
                vring,
                head_index,
                &mut reader,
                &mut writer,
                &mut signal_used_queue,
            )?;
        }

        if signal_used_queue {
            debug!("Notifying used queue");
            vring
                .signal_used_queue()
                .map_err(Error::NotificationFailed)?;
        }
        debug!("Processing control queue finished");

        Ok(())
    }

    fn handle_event(
        &self,
        device_event: u16,
        renderer: &mut Renderer,
        vrings: &[VringRwLock],
    ) -> IoResult<()> {
        match device_event {
            CONTROL_QUEUE | CURSOR_QUEUE => {
                let vring = &vrings
                    .get(device_event as usize)
                    .ok_or(Error::HandleEventUnknown)?;
                if self.event_idx_enabled {
                    // vm-virtio's Queue implementation only checks avail_index
                    // once, so to properly support EVENT_IDX we need to keep
                    // calling process_queue() until it stops finding new
                    // requests on the queue.
                    loop {
                        vring
                            .disable_notification()
                            .map_err(Error::ToggleNotifications)?;
                        self.process_queue(renderer, vring)?;
                        if !vring
                            .enable_notification()
                            .map_err(Error::ToggleNotifications)?
                        {
                            break;
                        }
                    }
                } else {
                    // Without EVENT_IDX, a single call is enough.
                    self.process_queue(renderer, vring)?;
                }
            }
            POLL_EVENT => {
                trace!("Handling POLL_EVENT");
                renderer.event_poll();
            }
            evt => {
                if let Some(entry) = self.delayed_frees.borrow_mut().remove(&u32::from(evt)) {
                    debug!("Handling delayed free event {entry:?} / {evt}");
                    let vring = &vrings
                        .get(CONTROL_QUEUE as usize)
                        .ok_or(Error::HandleEventUnknown)?;
                    vring
                        .add_used(entry.head_index, entry.response_len)
                        .map_err(Error::QueueAddUsed)?;
                    vring
                        .signal_used_queue()
                        .map_err(Error::NotificationFailed)?;
                } else {
                    error!("unhandled device_event: {device_event}");
                    // return Err(Error::HandleEventUnknown.into());
                }
            }
        }

        Ok(())
    }

    fn extract_backend_and_vring<'a>(
        &mut self,
        vrings: &'a [VringRwLock],
    ) -> (&'a VringRwLock, Option<Backend>) {
        let control_vring = &vrings[CONTROL_QUEUE as usize];
        (control_vring, self.backend.take())
    }

    fn lazy_init_and_handle_event(
        &mut self,
        device_event: u16,
        evset: EventSet,
        vrings: &[VringRwLock],
        _thread_id: usize,
    ) -> IoResult<Option<EventFd>> {
        debug!("Handle event called");
        if evset != EventSet::IN {
            return Err(Error::HandleEventNotEpollIn.into());
        }

        handle_adapter!(
            Renderer,
            TLS_NULL,
            |control_vring, backend| -> io::Result<Renderer> {
                Ok(Renderer::new(
                    control_vring,
                    &self.gpu_config,
                    self.proxy_factory.clone(),
                    backend,
                ))
            },
            self,
            device_event,
            vrings
        )
    }

    fn get_config(&self, offset: u32, size: u32) -> Vec<u8> {
        let offset = offset as usize;
        let size = size as usize;

        let buf = self.virtio_cfg.as_slice();

        if offset + size > buf.len() {
            return Vec::new();
        }

        buf[offset..offset + size].to_vec()
    }
}

/// `VhostUserBackend` trait methods
impl VhostUserBackend for VhostUserGpuBackend {
    type Vring = VringRwLock;
    type Bitmap = ();

    fn num_queues(&self) -> usize {
        debug!("Num queues called");
        NUM_QUEUES
    }

    fn max_queue_size(&self) -> usize {
        debug!("Max queues called");
        QUEUE_SIZE
    }

    fn features(&self) -> u64 {
        let features = (1 << VIRTIO_F_VERSION_1)
            | (1 << VIRTIO_F_RING_RESET)
            | (1 << VIRTIO_F_NOTIFY_ON_EMPTY)
            | (1 << VIRTIO_RING_F_EVENT_IDX)
            | (1 << VIRTIO_GPU_F_VIRGL)
            | (1 << VIRTIO_GPU_F_RESOURCE_BLOB)
            | (1 << VIRTIO_GPU_F_BLOB_ALIGNMENT)
            | (1 << VIRTIO_GPU_F_CONTEXT_INIT)
            | (1 << VIRTIO_GPU_F_BLOB_CTX_ID_FIX)
            | (1 << VIRTIO_GPU_F_QUBES_BLOB_READ)
            | if cfg!(feature = "xen") {
                // TODO: also on KVM but dynamically check if udmabuf found
                1 << VIRTIO_GPU_F_GUEST_SHAREABLE
            } else {
                // Perf benefit of VIRTIO_GPU_F_QUBES_PAYLOAD_POOL requires disabling this
                1 << VIRTIO_RING_F_INDIRECT_DESC
            }
            | VhostUserVirtioFeatures::PROTOCOL_FEATURES.bits();

        // let inner = self.inner.lock().unwrap();

        features
    }

    fn protocol_features(&self) -> VhostUserProtocolFeatures {
        debug!("Protocol features called");
        VhostUserProtocolFeatures::CONFIG
            | VhostUserProtocolFeatures::MQ
            | VhostUserProtocolFeatures::BACKEND_REQ
            | VhostUserProtocolFeatures::BACKEND_SEND_FD
            | VhostUserProtocolFeatures::SHMEM
    }

    fn acked_features(&self, features: u64) {
        self.inner.lock().unwrap().acked_features = features;
        debug!("Acked features: 0x{:x}", features);
    }

    fn set_event_idx(&self, enabled: bool) {
        self.inner.lock().unwrap().event_idx_enabled = enabled;
        debug!("Event idx set to: {enabled}");
    }

    fn update_memory(&self, mem: GuestMemoryAtomic<GuestMemoryMmap>) -> IoResult<()> {
        debug!("Update memory called");
        self.inner.lock().unwrap().mem = Some(mem);
        Ok(())
    }

    fn get_shmem_config(&self) -> IoResult<VhostUserShMemConfig> {
        debug!("Get shmem config called");
        // TODO: customizable size?
        Ok(VhostUserShMemConfig::new(2, &[0, 1 << 33]))
    }

    fn set_backend_req_fd(&self, backend: Backend) {
        debug!("Set backend called");
        self.inner.lock().unwrap().backend = Some(backend);
    }

    fn get_config(&self, offset: u32, size: u32) -> Vec<u8> {
        self.inner.lock().unwrap().get_config(offset, size)
    }

    fn exit_event(&self, _thread_index: usize) -> Option<(EventConsumer, EventNotifier)> {
        let inner = self.inner.lock().unwrap();
        let consumer = inner.exit_consumer.try_clone().ok()?;
        let notifier = inner.exit_notifier.try_clone().ok()?;
        Some((consumer, notifier))
    }

    fn handle_event(
        &self,
        device_event: u16,
        evset: EventSet,
        vrings: &[Self::Vring],
        thread_id: usize,
    ) -> IoResult<()> {
        let lock_epoll_handler = || {
            (match self.epoll_handler.lock() {
                Ok(h) => h,
                Err(poisoned) => poisoned.into_inner(),
            })
            .upgrade()
            .ok_or_else(|| Error::EpollHandler("Failed to upgrade epoll handler".to_string()))
        };

        let poll_event_fd = {
            let mut inner = self.inner.lock().unwrap();
            let res = inner.lazy_init_and_handle_event(device_event, evset, vrings, thread_id)?;
            if !inner.extra_eventfd_queue.borrow().is_empty() {
                let epoll_handler = lock_epoll_handler()?;
                for fd in inner.extra_eventfd_queue.borrow_mut().drain(..) {
                    // XXX: relying on the fd number to always fit in the u16 space currently offered by the awkward vhost-user-backend api
                    if let Err(err) = epoll_handler.register_listener(fd, EventSet::IN, fd as u64) {
                        warn!("Could not register delayed free on fd: {fd}: {err}");
                    } else {
                        debug!("Registered delayed free on fd: {fd}");
                    }
                }
            }
            res
        };

        if let Some(poll_event_fd) = poll_event_fd {
            let epoll_handler = lock_epoll_handler()?;
            epoll_handler
                .register_listener(
                    poll_event_fd.as_raw_fd(),
                    EventSet::IN,
                    u64::from(POLL_EVENT),
                )
                .map_err(Error::RegisterEpollListener)?;
            debug!("Registered POLL_EVENT on fd: {}", poll_event_fd.as_raw_fd());
            // store the fd, so it is not closed after exiting this scope
            self.poll_event_fd.lock().unwrap().replace(poll_event_fd);
        }

        Ok(())
    }
}
