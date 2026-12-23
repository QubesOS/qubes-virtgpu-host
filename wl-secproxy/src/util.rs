use wl_proxy::object::ObjectCoreApi;

/// Upper bound for any surface/viewport/deco dimension the proxy tracks,
/// forwards, or allocates for. Guest shm buffers themselves are not
/// restricted; only sizes derived from them are clamped here.
pub const MAX_SURFACE_DIM: i32 = 8192;

/// Upper bound for the display size of cursor surfaces; larger ones are
/// swallowed rather than shown.
pub const MAX_CURSOR_DIM: i32 = 64;

/// Upper bound for the display size of DND icon surfaces; larger ones are
/// swallowed rather than shown.
pub const MAX_DND_ICON_DIM: i32 = 256;

#[derive(Default, Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

pub fn fail_closed<O: wl_proxy::object::Object>(object: &std::rc::Rc<O>, code: u32, why: &str) {
    log::error!("{why}: tearing down the proxy");
    if let Some(client) = object.client() {
        client.display().send_error(object.clone(), code, why);
    }
    object.state().destroy();
}

#[derive(Default, Debug, Clone, PartialEq)]
pub struct Edges<T> {
    pub top: T,
    pub right: T,
    pub bottom: T,
    pub left: T,
}
