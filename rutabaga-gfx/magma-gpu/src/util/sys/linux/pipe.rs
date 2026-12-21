// Copyright 2026 Google
// SPDX-License-Identifier: MIT

use std::os::fd::AsFd;
use std::os::fd::AsRawFd;
use std::os::fd::BorrowedFd;
use std::os::fd::RawFd;

use rustix::io::read;
use rustix::io::write;
use rustix::pipe::pipe_with;
use rustix::pipe::PipeFlags;

use crate::util::OwnedDescriptor;
use crate::util::Result;

pub struct ReadPipe {
    descriptor: OwnedDescriptor,
}

pub struct WritePipe {
    descriptor: OwnedDescriptor,
}

pub fn create_pipe() -> Result<(ReadPipe, WritePipe)> {
    let (read_pipe, write_pipe) = pipe_with(PipeFlags::CLOEXEC)?;
    Ok((
        ReadPipe {
            descriptor: read_pipe.into(),
        },
        WritePipe {
            descriptor: write_pipe.into(),
        },
    ))
}

impl ReadPipe {
    pub fn read(&self, data: &mut [u8]) -> Result<usize> {
        let bytes_read = read(&self.descriptor, data)?;
        Ok(bytes_read)
    }
}

impl AsFd for ReadPipe {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.descriptor.as_fd()
    }
}

impl AsRawFd for ReadPipe {
    fn as_raw_fd(&self) -> RawFd {
        self.descriptor.as_raw_fd()
    }
}

impl WritePipe {
    pub fn new(descriptor: OwnedDescriptor) -> WritePipe {
        WritePipe { descriptor }
    }

    pub fn write(&self, data: &[u8]) -> Result<usize> {
        let bytes_written = write(self.descriptor.as_fd(), data)?;
        Ok(bytes_written)
    }

    pub fn try_clone(&self) -> Result<OwnedDescriptor> {
        Ok(self.descriptor.try_clone()?)
    }
}

impl AsFd for WritePipe {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.descriptor.as_fd()
    }
}

impl AsRawFd for WritePipe {
    fn as_raw_fd(&self) -> RawFd {
        self.descriptor.as_raw_fd()
    }
}
