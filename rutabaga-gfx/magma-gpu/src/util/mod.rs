// Copyright 2026 Google
// SPDX-License-Identifier: MIT

mod error;
mod memory_mapping;
mod sys;

pub mod defines;

pub use defines::*;
pub use error::Error;
pub use error::Result;
pub use memory_mapping::MemoryMapping;
pub use sys::platform::descriptor::MagmaDescriptorExt;
pub use sys::platform::descriptor::OwnedDescriptor;
pub use sys::platform::descriptor::RawDescriptor;
pub use sys::platform::event::create_event_pair;
pub use sys::platform::event::EventSignaler;
pub use sys::platform::event::EventWaiter;
pub use sys::platform::pipe::create_pipe;
pub use sys::platform::pipe::ReadPipe;
pub use sys::platform::pipe::WritePipe;
pub use sys::platform::tube::Tube;
pub use sys::platform::wait_context::WaitContext;
