// Copyright 2026 Google
// SPDX-License-Identifier: MIT

use std::io::Error as IoError;
use std::io::ErrorKind;
use std::io::IoSlice;
use std::io::IoSliceMut;
use std::mem::MaybeUninit;
use std::os::fd::AsFd;
use std::os::fd::AsRawFd;
use std::os::fd::BorrowedFd;
use std::os::fd::RawFd;
use std::path::Path;

use rustix::cmsg_space;
use rustix::net::connect;
use rustix::net::recvmsg;
use rustix::net::sendmsg;
use rustix::net::socket_with;
use rustix::net::socketpair;
use rustix::net::sockopt::socket_type;
use rustix::net::AddressFamily;
use rustix::net::RecvAncillaryBuffer;
use rustix::net::RecvAncillaryMessage;
use rustix::net::RecvFlags;
use rustix::net::ReturnFlags;
use rustix::net::SendAncillaryBuffer;
use rustix::net::SendAncillaryMessage;
use rustix::net::SendFlags;
use rustix::net::SocketAddrUnix;
use rustix::net::SocketFlags;
use rustix::net::SocketType;
use rustix::path::Arg;

use crate::util::Error;
use crate::util::OwnedDescriptor;
use crate::util::Result as MagmaGpuResult;
use crate::util::TubeType;
use crate::util::TUBE_MAX_IDENTIFIERS as MAX_IDENTIFIERS;

pub struct Tube {
    socket: OwnedDescriptor,
}

impl TryFrom<OwnedDescriptor> for Tube {
    type Error = Error;

    fn try_from(socket: OwnedDescriptor) -> Result<Self, Self::Error> {
        let ty = socket_type(&socket)?;
        match ty {
            SocketType::SEQPACKET | SocketType::STREAM => Ok(Tube { socket }),
            _ => Err(Error::Unsupported),
        }
    }
}

impl TryFrom<SocketType> for TubeType {
    type Error = IoError;

    fn try_from(ty: SocketType) -> Result<Self, Self::Error> {
        match ty {
            SocketType::SEQPACKET => Ok(TubeType::Packet),
            SocketType::STREAM => Ok(TubeType::Stream),
            ty => {
                log::warn!("Unsupported socket type {ty:?}");
                Err(IoError::from(ErrorKind::Unsupported))
            }
        }
    }
}

impl Tube {
    pub fn new<P: AsRef<Path> + Arg>(path: P, kind: TubeType) -> MagmaGpuResult<Tube> {
        let socket = match kind {
            TubeType::Packet => socket_with(
                AddressFamily::UNIX,
                SocketType::SEQPACKET,
                SocketFlags::empty(),
                None,
            )?,
            TubeType::Stream => socket_with(
                AddressFamily::UNIX,
                SocketType::STREAM,
                SocketFlags::CLOEXEC,
                None,
            )?,
        };

        let unix_addr = SocketAddrUnix::new(path)?;
        connect(&socket, &unix_addr)?;

        Ok(Tube {
            socket: socket.into(),
        })
    }

    pub fn pair() -> MagmaGpuResult<(Tube, OwnedDescriptor)> {
        let (tx, rx) = socketpair(
            AddressFamily::UNIX,
            SocketType::SEQPACKET,
            SocketFlags::CLOEXEC,
            None,
        )?;

        Ok((Tube { socket: tx.into() }, rx.into()))
    }

    pub fn send(
        &self,
        opaque_data: &[u8],
        descriptors: Vec<OwnedDescriptor>,
    ) -> MagmaGpuResult<usize> {
        let mut space = [MaybeUninit::<u8>::uninit(); cmsg_space!(ScmRights(MAX_IDENTIFIERS))];
        let mut cmsg_buffer = SendAncillaryBuffer::new(&mut space);

        let borrowed_fds: Vec<_> = descriptors.iter().map(AsFd::as_fd).collect();

        let cmsg = SendAncillaryMessage::ScmRights(&borrowed_fds);
        cmsg_buffer.push(cmsg);

        let bytes_sent = sendmsg(
            &self.socket,
            &[IoSlice::new(opaque_data)],
            &mut cmsg_buffer,
            SendFlags::NOSIGNAL,
        )?;

        Ok(bytes_sent)
    }

    pub fn receive(&self, opaque_data: &mut [u8]) -> MagmaGpuResult<(usize, Vec<OwnedDescriptor>)> {
        let mut iovecs = [IoSliceMut::new(opaque_data)];

        let mut space = [MaybeUninit::<u8>::uninit(); cmsg_space!(ScmRights(MAX_IDENTIFIERS))];
        let mut cmsg_buffer = RecvAncillaryBuffer::new(&mut space);
        let r = recvmsg(
            &self.socket,
            &mut iovecs,
            &mut cmsg_buffer,
            RecvFlags::CMSG_CLOEXEC,
        )?;

        let len = r.bytes;
        let mut received_descriptors: Vec<OwnedDescriptor> = Vec::new();

        // Iterate over received control messages
        for cmsg in cmsg_buffer.drain() {
            match cmsg {
                RecvAncillaryMessage::ScmRights(fds) => {
                    received_descriptors.extend(fds.into_iter().map(Into::into));
                }
                _ => return Err(Error::Unsupported), // Handle unexpected control messages
            }
        }

        if r.flags.contains(ReturnFlags::CTRUNC) {
            return Err(Error::WithContext(
                "control message truncated during Tube::receive",
            ));
        }

        Ok((len, received_descriptors))
    }
}

impl AsFd for Tube {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.socket.as_fd()
    }
}

impl AsRawFd for Tube {
    fn as_raw_fd(&self) -> RawFd {
        self.socket.as_raw_fd()
    }
}
