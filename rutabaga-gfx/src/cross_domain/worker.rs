// Copyright 2026 Magma-GPU project
// SPDX-License-Identifier: MIT

use std::mem::size_of;
use std::os::fd::AsRawFd;
use std::os::fd::FromRawFd;
use std::os::fd::IntoRawFd;
use std::sync::Arc;

use log::error;

use magma_gpu::util::DescriptorType;
use magma_gpu::util::Error as MagmaGpuError;
use magma_gpu::util::Handle as MagmaGpuHandle;
use magma_gpu::util::MagmaDescriptorExt;
use magma_gpu::util::OwnedDescriptor;
use magma_gpu::util::WritePipe;
use vmm_sys_util::epoll::ControlOperation;
use vmm_sys_util::epoll::Epoll;
use vmm_sys_util::epoll::EpollEvent;
use vmm_sys_util::epoll::EventSet;
use vmm_sys_util::eventfd::EventFd;

use crate::cross_domain::common::add_item;
use crate::cross_domain::common::CrossDomainItem;
use crate::cross_domain::common::CrossDomainItemState;
use crate::cross_domain::common::CrossDomainJob;
use crate::cross_domain::common::CrossDomainState;
use crate::cross_domain::common::EventWaiter;
use crate::cross_domain::common::RingWrite;
use crate::cross_domain::common::CROSS_DOMAIN_CONTEXT_CHANNEL_ID;
use crate::cross_domain::common::CROSS_DOMAIN_KILL_ID;
use crate::cross_domain::common::CROSS_DOMAIN_RESAMPLE_ID;
use crate::cross_domain::cross_domain_protocol::CrossDomainReadWrite;
use crate::cross_domain::cross_domain_protocol::CrossDomainSendReceive;
use crate::cross_domain::cross_domain_protocol::CROSS_DOMAIN_CMD_READ;
use crate::cross_domain::cross_domain_protocol::CROSS_DOMAIN_CMD_RECEIVE;
use crate::cross_domain::cross_domain_protocol::CROSS_DOMAIN_ID_TYPE_EVENT;
use crate::cross_domain::cross_domain_protocol::CROSS_DOMAIN_ID_TYPE_SOCKET;
use crate::cross_domain::cross_domain_protocol::CROSS_DOMAIN_ID_TYPE_VIRTGPU_BLOB;
use crate::cross_domain::cross_domain_protocol::CROSS_DOMAIN_ID_TYPE_WRITE_PIPE;
use crate::rutabaga_utils::RutabagaError;
use crate::rutabaga_utils::RutabagaFence;
use crate::rutabaga_utils::RutabagaFenceHandler;
use crate::rutabaga_utils::RutabagaResult;
use crate::rutabaga_utils::WaylandProxyFactory;
use wl_secproxy::SecProxy;
use wl_secproxy::VirtualClient;

const CROSS_DOMAIN_DEFAULT_BUFFER_SIZE: usize = 4096;
const CROSS_DOMAIN_MAX_SEND_RECV_SIZE: usize =
    CROSS_DOMAIN_DEFAULT_BUFFER_SIZE - size_of::<CrossDomainSendReceive>();
const EPOLL_EVENTS_MAX: usize = 16;

type FdAttachments = Vec<(usize, Vec<OwnedDescriptor>)>;
type ProxyOutput = (Vec<u8>, FdAttachments);

pub struct CrossDomainWorker {
    epoll: Epoll,
    state: Arc<CrossDomainState>,
    item_state: CrossDomainItemState,
    fence_handler: RutabagaFenceHandler,
    proxy: Option<SecProxy>,
    virtual_client: Option<VirtualClient>,
}

impl CrossDomainWorker {
    pub fn new(
        epoll: Epoll,
        state: Arc<CrossDomainState>,
        item_state: CrossDomainItemState,
        fence_handler: RutabagaFenceHandler,
    ) -> CrossDomainWorker {
        CrossDomainWorker {
            epoll,
            state,
            item_state,
            fence_handler,
            proxy: None,
            virtual_client: None,
        }
    }

    // Handles the fence according the the token according to the event token.  On success, a
    // boolean value indicating whether the worker thread should be stopped is returned.
    fn handle_fence(
        &mut self,
        fence: RutabagaFence,
        thread_resample_evt: &EventWaiter,
        receive_buf: &mut [u8],
    ) -> RutabagaResult<()> {
        if self.proxy.is_some() {
            if let Some((bytes, fds)) = self.dispatch_proxy()? {
                return self.process_proxy_receive(fence, &bytes, fds);
            }
        }

        let mut events_buffer = [EpollEvent::default(); EPOLL_EVENTS_MAX];
        let num_events = loop {
            match self.epoll.wait(-1, &mut events_buffer) {
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                result => break result.map_err(MagmaGpuError::from)?,
            }
        };
        let events = &events_buffer[..num_events];

        // The worker thread must:
        //
        // (1) Poll the ContextChannel (usually Wayland)
        // (2) Poll a number of WaylandReadPipes
        // (3) handle jobs from the virtio-gpu thread.
        //
        // We can only process one event at a time, because each `handle_fence` call is associated
        // with a guest virtio-gpu fence.  Signaling the fence means it's okay for the guest to
        // access ring data.  If two events are available at the same time (say a ContextChannel
        // event and a WaylandReadPipe event), and we write responses for both using the same guest
        // fence data, that will break the expected order of events.  We need the guest to generate
        // a new fence before we can resume polling.
        //
        // The CrossDomainJob queue guarantees a new fence has been generated before polling is
        // resumed.
        if let Some(event) = events.first() {
            let connection_id = event.data();
            let event_set = event.event_set();
            let readable = event_set.contains(EventSet::IN);
            let hung_up = event_set.contains(EventSet::HANG_UP);

            match connection_id {
                CROSS_DOMAIN_CONTEXT_CHANNEL_ID => {
                    if self.proxy.is_some() {
                        match self.dispatch_proxy()? {
                            Some((bytes, fds)) => {
                                self.process_proxy_receive(fence, &bytes, fds)?;
                            }
                            None => {
                                self.state.add_job(CrossDomainJob::HandleFence(fence));
                            }
                        }
                    } else {
                        self.process_receive(fence, receive_buf)?;
                    }
                }
                CROSS_DOMAIN_RESAMPLE_ID => {
                    // The resample event is triggered when the job queue is in the following state:
                    //
                    // [CrossDomain::AddReadPipe(..)] -> END
                    //
                    // After this event, the job queue will be the following state:
                    //
                    // [CrossDomain::AddReadPipe(..)] -> [CrossDomain::HandleFence(..)] -> END
                    //
                    // Fence handling is tied to some new data transfer across a pollable
                    // descriptor.  When we're adding new descriptors, we stop polling.
                    thread_resample_evt.wait()?;
                    self.state.add_job(CrossDomainJob::HandleFence(fence));
                }
                CROSS_DOMAIN_KILL_ID => {
                    self.fence_handler.call(fence);
                }
                _ => {
                    let mut items = self.item_state.lock().unwrap();
                    let mut cmd_read: CrossDomainReadWrite = Default::default();
                    let item_id: u32 = connection_id
                        .try_into()
                        .map_err(MagmaGpuError::TryFromIntError)?;
                    let bytes_read;

                    cmd_read.hdr.cmd = CROSS_DOMAIN_CMD_READ;
                    cmd_read.identifier = item_id;

                    let item = items
                        .table
                        .get_mut(&item_id)
                        .ok_or(RutabagaError::InvalidCrossDomainItemId)?;

                    match item {
                        CrossDomainItem::WaylandReadPipe(ref mut readpipe) => {
                            let ring_write = RingWrite::WriteFromPipe(cmd_read, readpipe, readable);
                            bytes_read = self.state.write_to_ring::<CrossDomainReadWrite>(
                                ring_write,
                                self.state.channel_ring_id,
                            )?;

                            // Zero bytes read indicates end-of-file on POSIX.
                            if hung_up && bytes_read == 0 {
                                self.epoll
                                    .ctl(
                                        ControlOperation::Delete,
                                        readpipe.as_raw_fd(),
                                        EpollEvent::default(),
                                    )
                                    .map_err(MagmaGpuError::from)?;
                            }
                        }
                        CrossDomainItem::Event(ref evt, _) => {
                            let ring_write = RingWrite::WriteFromEvent(cmd_read, evt, readable);
                            bytes_read = self.state.write_to_ring::<CrossDomainReadWrite>(
                                ring_write,
                                self.state.channel_ring_id,
                            )?;
                        }
                        _ => return Err(RutabagaError::InvalidCrossDomainItemType),
                    }

                    if hung_up && bytes_read == 0 {
                        items.table.remove(&item_id);
                    }

                    self.fence_handler.call(fence);
                }
            }
        } else {
            log::error!("cross-domain: no events");
        }

        Ok(())
    }

    fn convert_fds_to_identifiers(
        &mut self,
        cmd_receive: &mut CrossDomainSendReceive,
        files: Vec<OwnedDescriptor>,
    ) -> RutabagaResult<()> {
        let num_files = files.len();
        cmd_receive.num_identifiers = num_files
            .try_into()
            .map_err(MagmaGpuError::TryFromIntError)?;

        let iter = cmd_receive
            .identifiers
            .iter_mut()
            .zip(cmd_receive.identifier_types.iter_mut())
            .zip(cmd_receive.identifier_sizes.iter_mut())
            .map(|((i, it), is)| (i, it, is))
            .zip(files)
            .take(num_files);

        for ((identifier, identifier_type, identifier_size), file) in iter {
            {
                // Determine the descriptor type using the platform abstraction
                let desc_type = file
                    .determine_type()
                    .map_err(|e| RutabagaError::MagmaGpuError(e.into()))?;

                match desc_type {
                    DescriptorType::Event => {
                        *identifier_type = CROSS_DOMAIN_ID_TYPE_EVENT;
                        *identifier_size = 0;
                        // SAFETY: `file` is a valid eventfd received via SCM_RIGHTS.
                        let waiter =
                            EventWaiter(unsafe { EventFd::from_raw_fd(file.into_raw_fd()) });
                        // Both ends are made once here; CMD_WRITE is hot enough
                        // that it must not duplicate a descriptor per write.
                        let signaler = waiter.signaler()?;
                        *identifier = add_item(
                            &self.item_state,
                            CrossDomainItem::Event(Arc::new(waiter), Arc::new(signaler)),
                        );
                    }
                    DescriptorType::Memory(size, handle_type) => {
                        *identifier_type = CROSS_DOMAIN_ID_TYPE_VIRTGPU_BLOB;
                        *identifier_size = size;

                        let mesa_handle = MagmaGpuHandle {
                            os_handle: file,
                            handle_type,
                        };
                        *identifier =
                            add_item(&self.item_state, CrossDomainItem::Blob(mesa_handle));
                    }
                    DescriptorType::WritePipe => {
                        *identifier_type = CROSS_DOMAIN_ID_TYPE_WRITE_PIPE;
                        *identifier_size = 0;
                        let write_pipe = WritePipe::new(file);
                        *identifier = add_item(
                            &self.item_state,
                            CrossDomainItem::WaylandWritePipe(write_pipe),
                        );
                    }
                    DescriptorType::Socket => {
                        *identifier_type = CROSS_DOMAIN_ID_TYPE_SOCKET;
                        *identifier_size = 0;
                        *identifier = add_item(&self.item_state, CrossDomainItem::Socket(file));
                    }
                    _ => return Err(RutabagaError::InvalidCrossDomainItemType),
                }
            }
        }
        Ok(())
    }

    fn process_receive(
        &mut self,
        fence: RutabagaFence,
        receive_buf: &mut [u8],
    ) -> RutabagaResult<()> {
        let (len, files) = self.state.receive_msg(receive_buf)?;
        let mut cmd_receive: CrossDomainSendReceive = Default::default();
        cmd_receive.hdr.cmd = CROSS_DOMAIN_CMD_RECEIVE;
        cmd_receive.opaque_data_size = len.try_into().map_err(MagmaGpuError::TryFromIntError)?;
        self.convert_fds_to_identifiers(&mut cmd_receive, files)?;
        self.state.write_to_ring(
            RingWrite::Write(cmd_receive, Some(&receive_buf[0..len])),
            self.state.channel_ring_id,
        )?;
        self.fence_handler.call(fence);
        Ok(())
    }

    fn process_proxy_receive(
        &mut self,
        fence: RutabagaFence,
        data: &[u8],
        fd_attachments: FdAttachments,
    ) -> RutabagaResult<()> {
        let mut all_fds: Vec<OwnedDescriptor> = Vec::new();
        for (_, mut fds) in fd_attachments {
            all_fds.append(&mut fds);
        }
        let mut cmd_receive: CrossDomainSendReceive = Default::default();
        cmd_receive.hdr.cmd = CROSS_DOMAIN_CMD_RECEIVE;
        cmd_receive.opaque_data_size = data
            .len()
            .try_into()
            .map_err(MagmaGpuError::TryFromIntError)?;
        self.convert_fds_to_identifiers(&mut cmd_receive, all_fds)?;
        self.state.write_to_ring(
            RingWrite::Write(cmd_receive, Some(data)),
            self.state.channel_ring_id,
        )?;
        self.fence_handler.call(fence);
        Ok(())
    }

    fn dispatch_proxy(&mut self) -> RutabagaResult<Option<ProxyOutput>> {
        let Some(ref proxy) = self.proxy else {
            return Ok(None);
        };
        let Some(ref vc) = self.virtual_client else {
            return Ok(None);
        };
        proxy
            .before_poll()
            .map_err(|_| MagmaGpuError::WithContext("proxy before_poll failed"))?;
        proxy
            .dispatch_available()
            .map_err(|_| MagmaGpuError::WithContext("proxy dispatch failed"))?;
        let (bytes, fds) = match vc.sendmsg(CROSS_DOMAIN_MAX_SEND_RECV_SIZE) {
            Ok(v) => v,
            Err(e) => {
                error!("Worker halting due to: proxy sendmsg failed: {e}");
                return Err(MagmaGpuError::WithContext("proxy sendmsg failed").into());
            }
        };
        if bytes.is_empty() && fds.is_empty() {
            Ok(None)
        } else {
            Ok(Some((bytes, fds)))
        }
    }

    pub fn run(
        &mut self,
        thread_kill_evt: EventWaiter,
        thread_resample_evt: EventWaiter,
        proxy_factory: Option<(WaylandProxyFactory, std::path::PathBuf)>,
    ) -> RutabagaResult<()> {
        self.epoll
            .ctl(
                ControlOperation::Add,
                thread_resample_evt.as_raw_fd(),
                EpollEvent::new(EventSet::IN, CROSS_DOMAIN_RESAMPLE_ID),
            )
            .map_err(MagmaGpuError::from)?;
        self.epoll
            .ctl(
                ControlOperation::Add,
                thread_kill_evt.as_raw_fd(),
                EpollEvent::new(EventSet::IN, CROSS_DOMAIN_KILL_ID),
            )
            .map_err(MagmaGpuError::from)?;

        if let Some((factory, path)) = proxy_factory {
            let (proxy, virtual_client) = factory(&path).map_err(|e| {
                error!("Proxy factory failed: {e}");
                MagmaGpuError::WithContext("proxy factory failed")
            })?;
            self.epoll
                .ctl(
                    ControlOperation::Add,
                    proxy.poll_fd(),
                    EpollEvent::new(EventSet::IN, CROSS_DOMAIN_CONTEXT_CHANNEL_ID),
                )
                .map_err(MagmaGpuError::from)?;
            self.proxy = Some(proxy);
            self.virtual_client = Some(virtual_client);
        }

        let mut receive_buf: Vec<u8> = vec![0; CROSS_DOMAIN_MAX_SEND_RECV_SIZE];

        while let Some(job) = self.state.wait_for_job() {
            match job {
                CrossDomainJob::HandleFence(fence) => {
                    match self.handle_fence(fence, &thread_resample_evt, &mut receive_buf) {
                        Ok(()) => (),
                        Err(e) => {
                            error!("Worker halting due to: {e:?}");
                            self.fence_handler.call(fence);
                            return Err(e);
                        }
                    }
                }
                CrossDomainJob::ProxySend(data, fds) => {
                    if let Some(ref vc) = self.virtual_client {
                        if let Err(e) = vc.recvmsg(&data, fds) {
                            error!("Worker halting due to: proxy recvmsg failed: {e:?}");
                            return Err(MagmaGpuError::WithContext("proxy recvmsg failed").into());
                        }
                    }
                }
                CrossDomainJob::AddReadPipe(read_pipe_id) => {
                    let items = self.item_state.lock().unwrap();
                    let item = items
                        .table
                        .get(&read_pipe_id)
                        .ok_or(RutabagaError::InvalidCrossDomainItemId)?;

                    match item {
                        CrossDomainItem::WaylandReadPipe(read_pipe) => self
                            .epoll
                            .ctl(
                                ControlOperation::Add,
                                read_pipe.as_raw_fd(),
                                EpollEvent::new(EventSet::IN, read_pipe_id as u64),
                            )
                            .map_err(MagmaGpuError::from)?,
                        _ => {
                            error!("Worker halting due to AddReadPipe type mismatch");
                            return Err(RutabagaError::InvalidCrossDomainItemType);
                        }
                    }
                }
                CrossDomainJob::AddReadEvent(efd_id) => {
                    let items = self.item_state.lock().unwrap();
                    let item = items
                        .table
                        .get(&efd_id)
                        .ok_or(RutabagaError::InvalidCrossDomainItemId)?;

                    match item {
                        CrossDomainItem::Event(waiter, _) => self
                            .epoll
                            .ctl(
                                ControlOperation::Add,
                                waiter.as_raw_fd(),
                                EpollEvent::new(EventSet::IN, efd_id as u64),
                            )
                            .map_err(MagmaGpuError::from)?,
                        _ => {
                            error!("Worker halting due to AddReadEvent type mismatch");
                            return Err(RutabagaError::InvalidCrossDomainItemType);
                        }
                    }
                }
                CrossDomainJob::Finish => {
                    if let Some(ref proxy) = self.proxy {
                        proxy.destroy();
                    }
                    return Ok(());
                }
            }
        }

        Ok(())
    }
}
