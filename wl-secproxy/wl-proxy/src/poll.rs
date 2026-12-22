use {
    std::{
        io,
        os::fd::{AsRawFd, BorrowedFd, RawFd},
    },
    thiserror::Error,
    vmm_sys_util::epoll::{ControlOperation, Epoll, EpollEvent, EventSet},
};

#[derive(Debug, Error)]
pub(crate) enum PollError {
    #[error("could not create epoll fd")]
    Create(#[source] io::Error),
    #[error("could not read epoll events")]
    Read(#[source] io::Error),
    #[error("could not register socket with epoll")]
    Add(#[source] io::Error),
    #[error("could not update epoll interests")]
    Update(#[source] io::Error),
}

pub(crate) const MAX_EVENTS: usize = 16;

pub(crate) const READABLE: u32 = EventSet::IN.bits();
pub(crate) const WRITABLE: u32 = EventSet::OUT.bits();
pub(crate) const ERROR: u32 = EventSet::ERROR.bits() | EventSet::HANG_UP.bits();

#[derive(Copy, Clone, Default)]
pub(crate) struct PollEvent {
    pub u64: u64,
    pub events: u32,
}

pub(crate) struct Poller {
    epoll: Epoll,
}

impl Poller {
    pub(crate) fn new() -> Result<Self, PollError> {
        Ok(Self {
            epoll: Epoll::new().map_err(PollError::Create)?,
        })
    }

    pub(crate) fn fd(&self) -> RawFd {
        self.epoll.as_raw_fd()
    }

    pub(crate) fn read_events(
        &self,
        timeout: i32,
        events: &mut [PollEvent; MAX_EVENTS],
    ) -> Result<usize, PollError> {
        let mut epe = [EpollEvent::default(); MAX_EVENTS];
        let n = loop {
            match self.epoll.wait(timeout, &mut epe) {
                Ok(n) => break n,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(PollError::Read(e)),
            }
        };
        for (i, ev) in events.iter_mut().enumerate().take(n) {
            ev.u64 = epe[i].data();
            ev.events = epe[i].events() & (READABLE | WRITABLE | ERROR);
        }
        Ok(n)
    }

    pub(crate) fn register(&self, id: u64, fd: BorrowedFd<'_>) -> Result<(), PollError> {
        self.epoll
            .ctl(
                ControlOperation::Add,
                fd.as_raw_fd(),
                EpollEvent::new(EventSet::ONE_SHOT, id),
            )
            .map_err(PollError::Add)
    }

    pub(crate) fn unregister(&self, fd: BorrowedFd<'_>) {
        if let Err(e) = self.epoll.ctl(
            ControlOperation::Delete,
            fd.as_raw_fd(),
            EpollEvent::default(),
        ) {
            log::warn!("Could not remove a file descriptor from epoll: {e}");
        }
    }

    pub(crate) fn update_interests(
        &self,
        id: u64,
        fd: BorrowedFd<'_>,
        events: u32,
    ) -> Result<(), PollError> {
        let es = EventSet::from_bits_truncate(events) | EventSet::ONE_SHOT;
        self.epoll
            .ctl(
                ControlOperation::Modify,
                fd.as_raw_fd(),
                EpollEvent::new(es, id),
            )
            .map_err(PollError::Update)
    }

    pub(crate) fn register_edge_triggered(
        &self,
        id: u64,
        fd: BorrowedFd<'_>,
        events: u32,
    ) -> Result<(), PollError> {
        let es = EventSet::from_bits_truncate(events) | EventSet::EDGE_TRIGGERED;
        self.epoll
            .ctl(
                ControlOperation::Add,
                fd.as_raw_fd(),
                EpollEvent::new(es, id),
            )
            .map_err(PollError::Add)
    }
}
