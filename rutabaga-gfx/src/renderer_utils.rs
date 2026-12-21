// Copyright 2020 The ChromiumOS Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

//! renderer_utils: Utility functions and structs used by virgl_renderer and gfxstream.

use magma_gpu::util::OwnedDescriptor;

use crate::rutabaga_utils::RutabagaError;
use crate::rutabaga_utils::RutabagaFenceHandler;
use crate::rutabaga_utils::RutabagaResult;
use crate::RutabagaPaths;

pub fn ret_to_res(ret: i32) -> RutabagaResult<()> {
    match ret {
        0 => Ok(()),
        _ => Err(RutabagaError::ComponentError(ret)),
    }
}

pub struct RutabagaCookie {
    #[allow(dead_code)]
    pub render_server_fd: Option<OwnedDescriptor>,
    pub fence_handler: Option<RutabagaFenceHandler>,
    pub rutabaga_paths: Option<RutabagaPaths>,
}
