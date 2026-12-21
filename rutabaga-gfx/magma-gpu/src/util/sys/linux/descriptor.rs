// Copyright 2026 Google
// SPDX-License-Identifier: MIT

use std::fs::read_link;
use std::io::Error;
use std::io::ErrorKind;
use std::io::Result;
use std::os::fd::BorrowedFd;
use std::os::fd::OwnedFd;
use std::os::unix::io::AsRawFd;
use std::os::unix::io::FromRawFd;
use std::os::unix::io::RawFd;

use rustix::fs::fcntl_get_seals;
use rustix::fs::fcntl_getfl;
use rustix::fs::fstat;
use rustix::fs::seek;
use rustix::fs::FileType;
use rustix::fs::OFlags;
use rustix::fs::SealFlags;
use rustix::fs::SeekFrom;
use rustix::io::fcntl_getfd;
use rustix::io::fcntl_setfd;
use rustix::io::Errno;
use rustix::io::FdFlags;
use rustix::net::sockopt::socket_type;

use crate::util::DescriptorType;
use crate::util::MAGMA_GPU_HANDLE_TYPE_MEM_DMABUF;
use crate::util::MAGMA_GPU_HANDLE_TYPE_MEM_SHM;
use crate::util::MAGMA_MAP_ACCESS_READ;
use crate::util::MAGMA_MAP_ACCESS_RW;
use crate::util::MAGMA_MAP_ACCESS_WRITE;

pub type RawDescriptor = RawFd;
pub type OwnedDescriptor = OwnedFd;

/// Extension trait providing magma-specific descriptor operations on `OwnedFd`.
pub trait MagmaDescriptorExt {
    /// Validates (`>= 3`, open via `fcntl_getfd`, re-enables `CLOEXEC` on Unix)
    /// and adopts an inherited descriptor passed from a parent process.
    ///
    /// # Safety
    ///
    /// Caller must ensure exclusive ownership was transferred and nothing else
    /// in this process aliases or closes `raw`.
    unsafe fn try_from_inherited(raw: i64) -> Result<OwnedDescriptor>;

    fn set_cloexec(&self, cloexec: bool) -> Result<()>;
    fn determine_type(&self) -> Result<DescriptorType>;
    fn determine_map_access_mode(&self) -> Result<u32>;
}

impl MagmaDescriptorExt for OwnedFd {
    unsafe fn try_from_inherited(raw: i64) -> Result<OwnedDescriptor> {
        let raw_fd = RawFd::try_from(raw).map_err(|_| Error::from(ErrorKind::InvalidInput))?;
        if raw_fd < 3 {
            return Err(Error::from(ErrorKind::InvalidInput));
        }
        let flags = {
            // SAFETY: `raw_fd >= 3` satisfies `BorrowedFd`'s non-`-1` validity
            // invariant. By `try_from_inherited`'s `# Safety` contract, nothing
            // else in this process concurrently closes `raw_fd`. `fcntl_getfd`
            // probes whether `raw_fd` is open (returning `EBADF` otherwise), and
            // `borrowed` is dropped before adopting ownership.
            let borrowed = unsafe { BorrowedFd::borrow_raw(raw_fd) };
            fcntl_getfd(borrowed)?
        };
        // SAFETY: `fcntl_getfd` succeeded above, confirming `raw_fd` is an open
        // file descriptor (`>= 3`), and the caller guarantees exclusive ownership
        // was transferred with no aliases in this process.
        let owned = unsafe { OwnedFd::from_raw_fd(raw_fd) };
        fcntl_setfd(&owned, flags | FdFlags::CLOEXEC)?;
        Ok(owned)
    }

    fn set_cloexec(&self, cloexec: bool) -> Result<()> {
        let mut flags = fcntl_getfd(self)?;
        if cloexec {
            flags |= FdFlags::CLOEXEC;
        } else {
            flags &= !FdFlags::CLOEXEC;
        }
        fcntl_setfd(self, flags)?;
        Ok(())
    }

    fn determine_type(&self) -> Result<DescriptorType> {
        // Check for eventfd first (not seekable, special symlink)
        if let Ok(fd_path) = read_link(format!("/proc/self/fd/{}", self.as_raw_fd())) {
            let path_str = fd_path.to_string_lossy();
            if path_str.starts_with("anon_inode:[eventfd]") {
                return Ok(DescriptorType::Event);
            }
        }

        if let Ok(fd_stat) = fstat(self) {
            let fd_type = FileType::from_raw_mode(fd_stat.st_mode);
            if fd_type == FileType::Socket {
                return Ok(DescriptorType::Socket(socket_type(self)?.try_into()?));
            }
        }

        match seek(self, SeekFrom::End(0)) {
            Ok(seek_size) => {
                let size: u32 = seek_size
                    .try_into()
                    .map_err(|_| Error::from(ErrorKind::Unsupported))?;

                let handle_type = self.get_memory_handle_type()?;

                Ok(DescriptorType::Memory(size, handle_type))
            }
            _ => {
                let flags = fcntl_getfl(self)?;
                match flags & OFlags::ACCMODE {
                    OFlags::WRONLY => Ok(DescriptorType::WritePipe),
                    _ => Err(Error::from(ErrorKind::Unsupported)),
                }
            }
        }
    }

    fn determine_map_access_mode(&self) -> Result<u32> {
        let flags = fcntl_getfl(self)?;
        let mut access = match flags & OFlags::ACCMODE {
            OFlags::RDONLY => MAGMA_MAP_ACCESS_READ,
            OFlags::WRONLY => MAGMA_MAP_ACCESS_WRITE,
            OFlags::RDWR => MAGMA_MAP_ACCESS_RW,
            _ => return Err(Error::from(ErrorKind::Unsupported)),
        };
        // Access mode can be RDWR, but a write seal would still prevent RW mappings!
        let seals = match fcntl_get_seals(self) {
            Ok(seals) => seals,
            Err(Errno::INVAL) => SealFlags::empty(), // It's fine if the file does not support sealing
            Err(err) => return Err(err.into()),
        };
        if seals.contains(SealFlags::WRITE) || seals.contains(SealFlags::FUTURE_WRITE) {
            access &= !MAGMA_MAP_ACCESS_WRITE;
        }
        Ok(access)
    }
}

trait MemoryHandleType {
    fn get_memory_handle_type(&self) -> Result<u32>;
}

impl MemoryHandleType for OwnedFd {
    fn get_memory_handle_type(&self) -> Result<u32> {
        let fd_path = read_link(format!("/proc/self/fd/{}", self.as_raw_fd()))
            .map_err(|_| Error::from(ErrorKind::Unsupported))?;

        let path_str = fd_path.to_string_lossy();
        if path_str.starts_with("/dmabuf:") {
            Ok(MAGMA_GPU_HANDLE_TYPE_MEM_DMABUF)
        } else if path_str.starts_with("/memfd:") {
            Ok(MAGMA_GPU_HANDLE_TYPE_MEM_SHM)
        } else {
            // Default to SHM for unknown types
            Ok(MAGMA_GPU_HANDLE_TYPE_MEM_SHM)
        }
    }
}
