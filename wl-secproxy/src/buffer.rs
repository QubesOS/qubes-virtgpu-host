use std::{os::fd::OwnedFd, rc::Rc};

use rustix::fs::{MemfdFlags, SealFlags};
use wl_proxy::{
    object::ObjectCoreApi,
    protocols::wayland::{wl_buffer::WlBuffer, wl_shm::WlShmFormat, wl_shm_pool::WlShmPool},
};

use crate::{ProxyError, globals::Globals};

/// A simple ShmPool implementation backed by a growing memfd
pub struct SimpleBufferPool {
    fd: Rc<OwnedFd>,
    map: memmap2::MmapMut,
    pool: Rc<WlShmPool>,

    size: i32,
}

impl SimpleBufferPool {
    pub fn new(
        globals: &Rc<Globals>,
        width: i32,
        height: i32,
    ) -> Result<SimpleBufferPool, ProxyError> {
        let size = width * height * 4;
        let fd: OwnedFd = rustix::fs::memfd_create(c"wl-secproxy", MemfdFlags::ALLOW_SEALING)?;
        rustix::fs::fcntl_add_seals(&fd, SealFlags::SHRINK)?;
        rustix::fs::ftruncate(&fd, size as u64)?;
        let fd = Rc::new(fd);
        let pool = globals.wl_shm.new_send_create_pool(&fd, size);
        pool.set_forward_to_client(false);
        // SAFETY: The memfd is not truncated or sealed against writes for the
        // lifetime of this mapping; the pool only grows via `buffer`.
        let map = unsafe { memmap2::MmapOptions::default().map_mut(&fd) }?;
        Ok(SimpleBufferPool {
            fd,
            map,
            pool,
            size,
        })
    }

    pub fn destroy(&self) {
        let _ = self.pool.try_send_destroy();
    }

    pub fn buffer(
        &mut self,
        width: i32,
        height: i32,
    ) -> Result<(Rc<WlBuffer>, &mut memmap2::MmapMut), ProxyError> {
        let size = width * height * 4;
        if size > self.size {
            rustix::fs::ftruncate(&*self.fd, size as u64)?;
            self.pool.send_resize(size);
            // SAFETY: The remap may move the mapping; no other references to the
            // old mapping exist outside of this &mut self method.
            unsafe {
                self.map
                    .remap(size as usize, memmap2::RemapOptions::new().may_move(true))?
            };
            self.size = size;
        }

        let buf =
            self.pool
                .new_send_create_buffer(0, width, height, width * 4, WlShmFormat::ARGB8888);
        buf.set_forward_to_client(false);
        Ok((buf, &mut self.map))
    }
}
