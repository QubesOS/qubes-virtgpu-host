// Copyright 2025 Red Hat Inc
//
// SPDX-License-Identifier: Apache-2.0 or BSD-3-Clause

use std::{collections::BTreeMap, os::raw::c_void};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum VirtioGpuRing {
    Global,
    ContextSpecific { ctx_id: u32, ring_idx: u8 },
}

pub struct FenceDescriptor {
    pub ring: VirtioGpuRing,
    pub fence_id: u64,
    pub desc_index: u16,
    pub len: u32,
}

#[derive(Default)]
pub struct FenceState {
    pub descs: Vec<FenceDescriptor>,
    pub completed_fences: BTreeMap<VirtioGpuRing, u64>,
}

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Iovec {
    pub iov_base: *mut c_void,
    pub iov_len: usize,
}
