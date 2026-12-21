// Copyright 2018 The ChromiumOS Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

//! A crate for handling 3D virtio-gpu hypercalls using virglrenderer and cross-domain.

#![allow(uncommon_codepoints)] // XXX: WAT?

mod context_common;
mod cross_domain;
mod generated;
#[macro_use]
mod macros;
#[cfg(feature = "virgl_renderer")]
mod renderer_utils;
mod resource;
mod rutabaga_core;
mod rutabaga_utils;
#[cfg(feature = "virgl_renderer")]
mod virgl_renderer;

pub use magma_gpu::util::AsRawDescriptor as RutabagaAsRawDescriptor;
pub use magma_gpu::util::Error::Unsupported as RutabagaUnsupported;
pub use magma_gpu::util::FromRawDescriptor as RutabagaFromRawDescriptor;
pub use magma_gpu::util::Handle as RutabagaMagmaHandle;
pub use magma_gpu::util::IntoRawDescriptor as RutabagaIntoRawDescriptor;
pub use magma_gpu::util::MappedRegion as RutabagaMappedRegion;
pub use magma_gpu::util::OwnedDescriptor as RutabagaDescriptor;
pub use magma_gpu::util::RawDescriptor as RutabagaRawDescriptor;
pub use magma_gpu::util::MAGMA_GPU_HANDLE_TYPE_MEM_DMABUF as RUTABAGA_HANDLE_TYPE_MEM_DMABUF;
pub use magma_gpu::util::MAGMA_GPU_HANDLE_TYPE_MEM_OPAQUE_FD as RUTABAGA_HANDLE_TYPE_MEM_OPAQUE_FD;
pub use magma_gpu::util::MAGMA_GPU_HANDLE_TYPE_MEM_SHM as RUTABAGA_HANDLE_TYPE_MEM_SHM;

pub use crate::rutabaga_core::calculate_capset_mask;
pub use crate::rutabaga_core::calculate_capset_names;
pub use crate::rutabaga_core::Rutabaga;
pub use crate::rutabaga_core::RutabagaBuilder;
pub use crate::rutabaga_utils::*;
pub use magma_gpu::util::Handle as RutabagaHandle;
