# wl-secproxy

A Wayland proxy for untrusted clients, based on a cut-down version of the [wl-proxy] library.

[wl-proxy]: https://github.com/mahkoh/wl-proxy

* injects custom window decorations for security domain attribution (making it obvious which VM / remote host / etc. a window is coming from by assigning it a specific color)
	* which nicely extend to cover popups!
	* and the proxy tries really hard to ensure this cannot be bypassed with subsurface tricks
* takes a [security-context] for itself to make the compositor hide privileged protocols even from the proxy
* only exposes supported and allowlisted protocols
	* can even hide data-device (clipboard / drag & drop) — that breaks lots of clients on its own, but we implement it in the guest side proxy instead
* enforces some reasonable limits on the sizes of things and such
* provides monitor privacy mode (by default; opt-out) which hides real `wl_output`s and exposes a synthetic generic one, with only the scale passed through
  * only a fixed `enter` event and no `leave` on the fake monitor to guard against [probing for positions with subsurfaces](https://gitlab.freedesktop.org/emersion/wleird/-/merge_requests/37)

[security-context]: https://wayland.app/protocols/security-context-v1

In Qubes, it runs embedded into `qubes-virtgpu-host`'s cross-domain context worker to save on kernel round-trips and setup hassle; but it can also run standalone as a regular server e.g. to use with waypipe for forwarding from remote hosts.
