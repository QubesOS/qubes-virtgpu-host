// Copyright 2026 The ChromiumOS Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

use std::sync::Arc;

use magma_gpu::util::MemoryMapping;

use crate::RutabagaHandle;
use crate::rutabaga_utils::RutabagaIovec;

/// Plane layout information for a blob resource (strides, offsets, modifier).
#[derive(Copy, Clone, Default)]
pub struct PlaneInfo {
    pub strides: [u32; 4],
    pub offsets: [u32; 4],
    pub modifier: u64,
}

/// A Rutabaga resource.  Assumes a single-threaded library.
pub struct RutabagaResource {
    pub resource_id: u32,
    pub handle: Option<Arc<RutabagaHandle>>,
    pub blob_mem: u32,
    pub blob_flags: u32,
    pub map_info: Option<u32>,
    pub plane_info: Option<PlaneInfo>,
    pub backing_iovecs: Option<Vec<RutabagaIovec>>,
    /// Bitmask of components that have already imported this resource
    pub component_mask: u8,
    pub size: u64,
    pub mapping: Option<Arc<MemoryMapping>>,
}
