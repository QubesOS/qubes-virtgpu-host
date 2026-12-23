use std::{os::unix::prelude::OwnedFd, rc::Rc};

use wl_proxy::{
    object::ObjectCoreApi,
    protocols::{
        linux_dmabuf_v1::{
            zwp_linux_buffer_params_v1::{
                ZwpLinuxBufferParamsV1, ZwpLinuxBufferParamsV1Flags, ZwpLinuxBufferParamsV1Handler,
            },
            zwp_linux_dmabuf_v1::{ZwpLinuxDmabufV1, ZwpLinuxDmabufV1Handler},
        },
        single_pixel_buffer_v1::wp_single_pixel_buffer_manager_v1::{
            WpSinglePixelBufferManagerV1, WpSinglePixelBufferManagerV1Handler,
        },
        wayland::{
            wl_buffer::{WlBuffer, WlBufferHandler},
            wl_shm::{WlShm, WlShmFormat, WlShmHandler},
            wl_shm_pool::{WlShmPool, WlShmPoolHandler},
        },
    },
};

pub struct ClientWlBuffer {
    pub width: i32,
    pub height: i32,
}

impl WlBufferHandler for ClientWlBuffer {}

pub struct ClientWpSinglePixelBufferManagerV1;

impl WpSinglePixelBufferManagerV1Handler for ClientWpSinglePixelBufferManagerV1 {
    fn handle_create_u32_rgba_buffer(
        &mut self,
        slf: &Rc<WpSinglePixelBufferManagerV1>,
        id: &Rc<WlBuffer>,
        r: u32,
        g: u32,
        b: u32,
        a: u32,
    ) {
        id.set_handler(ClientWlBuffer {
            width: 1,
            height: 1,
        });
        slf.send_create_u32_rgba_buffer(id, r, g, b, a);
    }
}

pub struct ClientWlShm;

impl WlShmHandler for ClientWlShm {
    fn handle_create_pool(
        &mut self,
        slf: &Rc<WlShm>,
        id: &Rc<WlShmPool>,
        fd: &Rc<OwnedFd>,
        size: i32,
    ) {
        id.set_handler(ClientWlShmPool {});
        slf.send_create_pool(id, fd, size);
    }
}

pub struct ClientWlShmPool {}

impl WlShmPoolHandler for ClientWlShmPool {
    fn handle_create_buffer(
        &mut self,
        slf: &Rc<WlShmPool>,
        id: &Rc<WlBuffer>,
        offset: i32,
        width: i32,
        height: i32,
        stride: i32,
        format: WlShmFormat,
    ) {
        id.set_handler(ClientWlBuffer { width, height });
        slf.send_create_buffer(id, offset, width, height, stride, format);
    }

    fn handle_destroy(&mut self, slf: &Rc<WlShmPool>) {
        slf.send_destroy();
        slf.delete_id(); // HACK: workaround for wl-cross-domain-proxy's ID reuse trick
        // (https://gitlab.freedesktop.org/wayland/wayland/-/issues/561#note_3385478)
    }
}

pub struct ClientZwpLinuxDmabufV1;

impl ZwpLinuxDmabufV1Handler for ClientZwpLinuxDmabufV1 {
    fn handle_create_params(
        &mut self,
        slf: &Rc<ZwpLinuxDmabufV1>,
        params_id: &Rc<ZwpLinuxBufferParamsV1>,
    ) {
        params_id.set_handler(ClientZwpLinuxBufferParamsV1 { size: None });
        slf.send_create_params(params_id);
    }
}

pub struct ClientZwpLinuxBufferParamsV1 {
    size: Option<(i32, i32)>,
}

impl ZwpLinuxBufferParamsV1Handler for ClientZwpLinuxBufferParamsV1 {
    fn handle_create(
        &mut self,
        slf: &Rc<ZwpLinuxBufferParamsV1>,
        width: i32,
        height: i32,
        format: u32,
        flags: ZwpLinuxBufferParamsV1Flags,
    ) {
        self.size = Some((width, height));
        slf.send_create(width, height, format, flags);
    }

    fn handle_created(&mut self, slf: &Rc<ZwpLinuxBufferParamsV1>, buffer: &Rc<WlBuffer>) {
        if let Some((width, height)) = self.size {
            buffer.set_handler(ClientWlBuffer { width, height });
        } else {
            log::warn!("dma-buf created without size {slf:?} {buffer:?}");
        }
        slf.send_created(buffer);
    }

    fn handle_create_immed(
        &mut self,
        slf: &Rc<ZwpLinuxBufferParamsV1>,
        buffer_id: &Rc<WlBuffer>,
        width: i32,
        height: i32,
        format: u32,
        flags: ZwpLinuxBufferParamsV1Flags,
    ) {
        buffer_id.set_handler(ClientWlBuffer { width, height });
        slf.send_create_immed(buffer_id, width, height, format, flags);
    }
}
