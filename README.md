**This is NOT used in Qubes YET. But will be in the upcoming TECHNICAL PREVIEW of virtio-gpu support. Preview means preview, this is still in-development and not production quality.**

# Qubes Virtio-GPU Device Server (qubes-virtgpu-host)

This is a `vhost-user` backend server implementing the subset of `virtio-gpu` relevant for desktop integration:

- only `CROSS_DOMAIN` and `DRM` context types are supported, none of the legacy ones;
- only blob resources are supported, not transfer-based 2d/3d resources;
- absolutely no virtual monitors (scanout/cursors).

The codebase is derived from [vhost-device]'s `vhost-device-gpu`, simplified and pivoted towards a completely different subset of features.
The bulk of the actual implementation is powered by (a stripped-down vendored copy of) [rutabaga_gfx], which implements `CROSS_DOMAIN` internally but calls into [virglrenderer] for `DRM`.

The supported guest/client counterpart is [wl-cross-domain-proxy]. (You probably could use one of its predecessors but… why?!)

[vhost-device]: https://github.com/rust-vmm/vhost-device
[rutabaga_gfx]: https://github.com/magma-gpu/rutabaga_gfx
[virglrenderer]: https://gitlab.freedesktop.org/virgl/virglrenderer
[wl-cross-domain-proxy]: https://codeberg.org/drakulix/wl-cross-domain-proxy

## Running on KVM

`qubes-virtgpu-host` works with KVM-based VMMs that support a recent-enough `vhost-user` protocol, namely the `SHMEM_MAP` feature must be implemented (and its flag must have the final agreed-upon value of `0x0040_0000`!)

[crosvm](https://crosvm.dev/) (at least the latest git version) worked well, though not tested in a while:

```sh
cargo run -- --socket-path /tmp/gpu.sock --capset cross-domain,drm &
crosvm run --vhost-user gpu,max-queue-size=1024,socket=/tmp/gpu.sock # ...
```

## Running on Xen

`qubes-virtgpu-host` works with [qubes-vhost-frontend] and our patched Linux kernel (currently only [qubes-dev WIP]).
We use guest memory buffers granted to the host, so lots of modifications related to that were implemented across the stack.

It must be built with the Xen feature:

```sh
cargo build --release --features xen
```

Currently in development, these things need to be launched in different terminals:

```sh
sudo qubes-vhost-frontend
```

```sh
qubes-virtgpu-host -c drm,cross-domain -s /tmp/owo/gpu.sock
```

```sh
bus.sh DOMAIN_ID
```

where `bus.sh` is

```sh
#!/bin/bash
D=$1
DEV=16
SIZE=4K
TY=virtio_mmio

xenstore-write /local/domain/$D/device/$TY/$DEV/state 0
xenstore-chmod -r /local/domain/$D/device/$TY/$DEV w$D

xenstore-write /local/domain/0/backend/$TY/$D/$DEV/frontend /local/domain/$D/device/$TY/$DEV
xenstore-write /local/domain/0/backend/$TY/$D/$DEV/frontend-id $D # xxx
xenstore-write /local/domain/0/backend/$TY/$D/$DEV/type $DEV
xenstore-write /local/domain/0/backend/$TY/$D/$DEV/base 0xfd000000 # or: 0x104000000, 0x207000000 ..
xenstore-write /local/domain/0/backend/$TY/$D/$DEV/size $SIZE
xenstore-chmod -r /local/domain/0/backend/$TY/$D/$DEV r$D

xenstore-write /local/domain/$D/device/$TY/$DEV/backend /local/domain/0/backend/$TY/$D/$DEV
xenstore-write /local/domain/$D/device/$TY/$DEV/backend-id 0
xenstore-write /local/domain/$D/device/$TY/$DEV/state 1
xenstore-write /local/domain/0/backend/$TY/$D/$DEV/state 1
```

(XXX: FOR NOW you might need to adjust `base` which varies with frontend RAM size, read `/proc/iomem` and pick an aligned address between RAM and Xen scratchpad..)

Proper Xen toolstack support for provisioning is coming very soon.

[qubes-vhost-frontend]: https://github.com/QubesOS/qubes-vhost-frontend
[qubes-dev WIP]: https://github.com/QubesOS/linux-next/commits/qubes-dev/

## License

`qubes-virtgpu-host` is available under a dual BSD-3-Clause/Apache-2 license.
