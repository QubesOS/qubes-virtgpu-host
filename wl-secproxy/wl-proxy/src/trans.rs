use {
    crate::utils::bytes::{as_bytes, as_bytes_mut},
    std::{
        collections::VecDeque,
        io,
        mem::{self, MaybeUninit},
        os::fd::{AsFd, BorrowedFd, OwnedFd},
        rc::Rc,
    },
    thiserror::Error,
};

const WORD_SIZE: usize = size_of::<u32>();
const MAX_MESSAGE_SIZE: usize = 4096;
const MAX_MESSAGE_WORDS: usize = MAX_MESSAGE_SIZE / WORD_SIZE;
const BUFFER_LEN: usize = MAX_MESSAGE_WORDS * 2;
const BUFFER_SIZE: usize = BUFFER_LEN * WORD_SIZE;
const HEADER_WORDS: usize = 2;
const HEADER_SIZE: usize = HEADER_WORDS * WORD_SIZE;

pub(crate) struct InputBuffer {
    buffer: [u32; BUFFER_LEN],
    valid_from_word: usize,
    valid_bytes: usize,
}

pub(crate) struct OutputBuffer {
    buffer: [u32; BUFFER_LEN],
    valid_from_byte: usize,
    valid_to_byte: usize,
    fds: VecDeque<Rc<OwnedFd>>,
    fd_offsets: VecDeque<FdOffset>,
}

struct FdOffset {
    offset_bytes: usize,
    num_fds: usize,
}

#[derive(Eq, PartialEq)]
pub(crate) enum FlushResult {
    Done,
    Blocked,
}

pub(crate) struct MessageFormatter<'a> {
    pub(crate) buffer: &'a mut [u32],
    pub(crate) words_written: usize,
    pub(crate) fds: &'a mut VecDeque<Rc<OwnedFd>>,
    old_fds_len: usize,
    fd_offsets: &'a mut VecDeque<FdOffset>,
    valid_to_byte: &'a mut usize,
}

/// Output drained from a client endpoint: wayland bytes plus fd attachments
/// as `(byte_offset, fds)` pairs with SCM_RIGHTS semantics.
pub type DrainedOutput = (Vec<u8>, Vec<(usize, Vec<OwnedFd>)>);

#[derive(Default)]
pub(crate) struct OutputSwapchain {
    pending: VecDeque<Box<OutputBuffer>>,
    stash: Vec<Box<OutputBuffer>>,
}

#[derive(Debug, Error)]
pub enum TransError {
    #[error("failed to read from socket")]
    ReadFromSocket(#[source] io::Error),
    #[error("failed to write to socket")]
    WriteToSocket(#[source] io::Error),
    #[error("the connection is closed")]
    Closed,
    #[error("message has a supposed length {0} < {HEADER_SIZE}")]
    MessageTooSmall(usize),
    #[error("message has a supposed length {0} > {MAX_MESSAGE_SIZE}")]
    MessageTooLarge(usize),
    #[error("message has a supposed length {0} that is not a multiple of {WORD_SIZE}")]
    MessageNotAligned(usize),
    #[error("failed to duplicate fd")]
    FdDuplicate(#[source] io::Error),
}

pub(crate) trait Transport {
    fn read_from(
        &self,
        buffer: &mut InputBuffer,
        fds: &mut VecDeque<Rc<OwnedFd>>,
    ) -> Result<(), TransError>;
    fn flush(&self, outgoing: &mut OutputSwapchain) -> Result<FlushResult, TransError>;
    fn fd(&self) -> Option<BorrowedFd<'_>>;
}

pub(crate) struct SocketTransport {
    pub(crate) socket: Rc<OwnedFd>,
}

impl Transport for SocketTransport {
    fn read_from(
        &self,
        buffer: &mut InputBuffer,
        fds: &mut VecDeque<Rc<OwnedFd>>,
    ) -> Result<(), TransError> {
        read_from_socket(self.socket.as_fd(), buffer, fds)
    }

    fn flush(&self, outgoing: &mut OutputSwapchain) -> Result<FlushResult, TransError> {
        outgoing.flush(self.socket.as_fd())
    }

    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.socket.as_fd())
    }
}

pub(crate) struct VirtualTransport;

impl Transport for VirtualTransport {
    fn read_from(
        &self,
        _buffer: &mut InputBuffer,
        _fds: &mut VecDeque<Rc<OwnedFd>>,
    ) -> Result<(), TransError> {
        Ok(())
    }

    fn flush(&self, _outgoing: &mut OutputSwapchain) -> Result<FlushResult, TransError> {
        Ok(FlushResult::Done)
    }

    fn fd(&self) -> Option<BorrowedFd<'_>> {
        None
    }
}

pub(crate) fn read_message<'a, T: Transport>(
    transport: &T,
    may_read: &mut bool,
    buffer: &'a mut InputBuffer,
    fds: &mut VecDeque<Rc<OwnedFd>>,
) -> Result<Option<&'a [u32]>, TransError> {
    if buffer.valid_bytes == 0 {
        buffer.valid_from_word = 0;
    }
    if buffer.valid_from_word + HEADER_WORDS > BUFFER_LEN {
        buffer.buffer.copy_within(buffer.valid_from_word.., 0);
        buffer.valid_from_word = 0;
    }
    if buffer.valid_bytes < HEADER_SIZE {
        if mem::take(may_read) {
            transport.read_from(buffer, fds)?;
        }
        if buffer.valid_bytes < HEADER_SIZE {
            return Ok(None);
        }
    }
    let size = (buffer.buffer[buffer.valid_from_word + 1] >> 16) as usize;
    if size < HEADER_SIZE {
        return Err(TransError::MessageTooSmall(size));
    }
    if size > MAX_MESSAGE_SIZE {
        return Err(TransError::MessageTooLarge(size));
    }
    if size % WORD_SIZE != 0 {
        return Err(TransError::MessageNotAligned(size));
    }
    let size_words = size / WORD_SIZE;
    if buffer.valid_from_word + size_words > BUFFER_LEN {
        let start = buffer.valid_from_word * WORD_SIZE;
        let buf = as_bytes_mut(&mut buffer.buffer);
        buf.copy_within(start..start + buffer.valid_bytes, 0);
        buffer.valid_from_word = 0;
    };
    if size > buffer.valid_bytes {
        if mem::take(may_read) {
            transport.read_from(buffer, fds)?;
        }
        if size > buffer.valid_bytes {
            return Ok(None);
        }
    }
    let start = buffer.valid_from_word;
    let end = start + size_words;
    buffer.valid_from_word += size_words;
    buffer.valid_bytes -= size;
    Ok(Some(&buffer.buffer[start..end]))
}

pub(crate) fn feed_input(
    buffer: &mut InputBuffer,
    fds: &mut VecDeque<Rc<OwnedFd>>,
    data: &[u8],
    new_fds: Vec<OwnedFd>,
) -> Result<(), TransError> {
    if buffer.valid_from_word > 0 {
        let start = buffer.valid_from_word * WORD_SIZE;
        let buf = as_bytes_mut(&mut buffer.buffer);
        buf.copy_within(start..start + buffer.valid_bytes, 0);
        buffer.valid_from_word = 0;
    }
    if buffer.valid_bytes + data.len() > BUFFER_SIZE {
        return Err(TransError::MessageTooLarge(data.len()));
    }
    let buf = as_bytes_mut(&mut buffer.buffer);
    buf[buffer.valid_bytes..buffer.valid_bytes + data.len()].copy_from_slice(data);
    buffer.valid_bytes += data.len();
    for fd in new_fds {
        fds.push_back(Rc::new(fd));
    }
    Ok(())
}

fn read_from_socket(
    fd: BorrowedFd<'_>,
    buffer: &mut InputBuffer,
    fds: &mut VecDeque<Rc<OwnedFd>>,
) -> Result<(), TransError> {
    let iovec =
        &mut as_bytes_mut(&mut buffer.buffer[buffer.valid_from_word..])[buffer.valid_bytes..];
    let mut iov = [io::IoSliceMut::new(iovec)];
    let mut control_buf = [MaybeUninit::uninit(); 128];
    let mut control = rustix::net::RecvAncillaryBuffer::new(&mut control_buf);
    let msg = match rustix::net::recvmsg(
        fd,
        &mut iov,
        &mut control,
        rustix::net::RecvFlags::CMSG_CLOEXEC | rustix::net::RecvFlags::DONTWAIT,
    ) {
        Ok(m) => m,
        Err(rustix::io::Errno::AGAIN) => return Ok(()),
        Err(e) => return Err(TransError::ReadFromSocket(e.into())),
    };
    buffer.valid_bytes += msg.bytes;
    for cmsg in control.drain() {
        if let rustix::net::RecvAncillaryMessage::ScmRights(iter) = cmsg {
            for fd in iter {
                fds.push_back(Rc::new(fd));
            }
        }
    }
    Ok(())
}

pub(crate) fn flush_buffer(
    socket: BorrowedFd<'_>,
    buffer: &mut OutputBuffer,
) -> Result<FlushResult, TransError> {
    loop {
        if buffer.valid_to_byte == buffer.valid_from_byte {
            return Ok(FlushResult::Done);
        }
        if write_to_socket(socket, buffer)? == FlushResult::Blocked {
            return Ok(FlushResult::Blocked);
        }
    }
}

fn write_to_socket(
    socket: BorrowedFd<'_>,
    buffer: &mut OutputBuffer,
) -> Result<FlushResult, TransError> {
    let start = buffer.valid_from_byte;
    let mut end = buffer.valid_to_byte;
    let mut fd_offset = None;
    if let Some(fdo) = buffer.fd_offsets.front()
        && fdo.offset_bytes == start
    {
        fd_offset = buffer.fd_offsets.pop_front();
    }
    if let Some(fdo) = buffer.fd_offsets.front() {
        end = fdo.offset_bytes;
    }
    let mut control_buf = [MaybeUninit::uninit(); 128];
    let mut control = rustix::net::SendAncillaryBuffer::new(&mut control_buf);
    let fds: Vec<BorrowedFd> = fd_offset
        .as_ref()
        .map(|fdo| {
            buffer
                .fds
                .iter()
                .take(fdo.num_fds)
                .map(|fd| fd.as_fd())
                .collect()
        })
        .unwrap_or_default();
    if !fds.is_empty() {
        control.push(rustix::net::SendAncillaryMessage::ScmRights(&fds));
    }
    let buf = &as_bytes(&buffer.buffer[..])[start..end];
    let iov = [io::IoSlice::new(buf)];
    match rustix::net::sendmsg(
        socket,
        &iov,
        &mut control,
        rustix::net::SendFlags::NOSIGNAL | rustix::net::SendFlags::DONTWAIT,
    ) {
        Ok(n) => {
            if let Some(fdo) = fd_offset {
                buffer.fds.drain(..fdo.num_fds);
            }
            buffer.valid_from_byte += n;
            Ok(FlushResult::Done)
        }
        Err(rustix::io::Errno::AGAIN) => {
            if let Some(fdo) = fd_offset {
                buffer.fd_offsets.push_front(fdo);
            }
            Ok(FlushResult::Blocked)
        }
        Err(rustix::io::Errno::CONNRESET) | Err(rustix::io::Errno::PIPE) => Err(TransError::Closed),
        Err(e) => Err(TransError::WriteToSocket(e.into())),
    }
}

impl Default for InputBuffer {
    fn default() -> Self {
        Self {
            buffer: [0; BUFFER_LEN],
            valid_from_word: 0,
            valid_bytes: 0,
        }
    }
}

impl Default for OutputBuffer {
    fn default() -> Self {
        Self {
            buffer: [0; BUFFER_LEN],
            valid_from_byte: 0,
            valid_to_byte: 0,
            fds: Default::default(),
            fd_offsets: Default::default(),
        }
    }
}

impl OutputBuffer {
    pub(crate) fn formatter(&mut self) -> Option<MessageFormatter<'_>> {
        if self.valid_from_byte == self.valid_to_byte {
            self.valid_from_byte = 0;
            self.valid_to_byte = 0;
        }
        if self.valid_to_byte + MAX_MESSAGE_SIZE > BUFFER_SIZE {
            return None;
        }
        assert_eq!(self.valid_to_byte % WORD_SIZE, 0);
        Some(MessageFormatter {
            buffer: &mut self.buffer[self.valid_to_byte / 4..],
            words_written: 0,
            old_fds_len: self.fds.len(),
            fds: &mut self.fds,
            fd_offsets: &mut self.fd_offsets,
            valid_to_byte: &mut self.valid_to_byte,
        })
    }
}

impl Drop for MessageFormatter<'_> {
    fn drop(&mut self) {
        assert!(self.words_written >= HEADER_WORDS);
        let num_fds = self.fds.len() - self.old_fds_len;
        if num_fds > 0 {
            self.fd_offsets.push_back(FdOffset {
                offset_bytes: *self.valid_to_byte,
                num_fds,
            });
        }
        let message_size = self.words_written * 4;
        self.buffer[1] |= (message_size as u32) << 16;
        *self.valid_to_byte += message_size;
    }
}

impl OutputSwapchain {
    pub(crate) fn pending_bytes(&self) -> usize {
        self.pending
            .iter()
            .map(|buf| buf.valid_to_byte - buf.valid_from_byte)
            .sum()
    }

    pub(crate) fn formatter(&mut self) -> MessageFormatter<'_> {
        if let Some(last) = self.pending.back_mut()
            && let Some(fmt) = last.formatter()
        {
            // SAFETY: This is a limitation in the borrow checker. Without this transmute, the
            // return causes the self.pending borrow to last till the end of the function.
            // The transmute is between identical types with the same lifetime.
            return unsafe { mem::transmute::<MessageFormatter<'_>, MessageFormatter<'_>>(fmt) };
        }
        let fmt = self.stash.pop().unwrap_or_default();
        self.pending.push_back(fmt);
        self.pending.back_mut().unwrap().formatter().unwrap()
    }

    pub(crate) fn flush(&mut self, fd: BorrowedFd<'_>) -> Result<FlushResult, TransError> {
        while let Some(buf) = self.pending.front_mut() {
            match flush_buffer(fd, buf)? {
                FlushResult::Done => {
                    let buf = self.pending.pop_front().unwrap();
                    self.stash.push(buf);
                }
                FlushResult::Blocked => return Ok(FlushResult::Blocked),
            }
        }
        Ok(FlushResult::Done)
    }

    pub(crate) fn drain_output(
        &mut self,
        max_bytes: usize,
    ) -> Result<DrainedOutput, TransError> {
        let mut all_bytes = Vec::new();
        let mut all_fds: Vec<(usize, Vec<OwnedFd>)> = Vec::new();
        while all_bytes.len() < max_bytes {
            let Some(buf) = self.pending.front_mut() else {
                break;
            };
            let available = buf.valid_to_byte - buf.valid_from_byte;
            if available == 0 {
                let buf = self.pending.pop_front().unwrap();
                self.stash.push(buf);
                continue;
            }
            let remaining = max_bytes - all_bytes.len();
            let drain_len = available.min(remaining);
            let start = buf.valid_from_byte;
            let end = start + drain_len;
            let base_offset = all_bytes.len();
            let bytes = &as_bytes(&buf.buffer[..])[start..end];
            all_bytes.extend_from_slice(bytes);
            while let Some(fdo) = buf.fd_offsets.front() {
                if fdo.offset_bytes >= end {
                    break;
                }
                let fdo = buf.fd_offsets.pop_front().unwrap();
                let offset = base_offset + fdo.offset_bytes.saturating_sub(start);
                let mut fds = Vec::with_capacity(fdo.num_fds);
                for rc_fd in buf.fds.drain(..fdo.num_fds) {
                    match Rc::try_unwrap(rc_fd) {
                        Ok(fd) => fds.push(fd),
                        Err(rc) => fds.push(rc.try_clone().map_err(TransError::FdDuplicate)?),
                    }
                }
                all_fds.push((offset, fds));
            }
            buf.valid_from_byte = end;
            if buf.valid_from_byte >= buf.valid_to_byte {
                let mut buf = self.pending.pop_front().unwrap();
                buf.valid_from_byte = 0;
                buf.valid_to_byte = 0;
                self.stash.push(buf);
            }
        }
        Ok((all_bytes, all_fds))
    }
}
