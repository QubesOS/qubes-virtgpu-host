use wl_proxy::object::ObjectCoreApi;

#[derive(Default, Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

pub fn fail_closed<O: wl_proxy::object::Object>(object: &std::rc::Rc<O>, why: &str) {
    log::error!("{why}: tearing down the proxy");
    if let Some(client) = object.client() {
        // wl_display error code 1: invalid_method
        client.display().send_error(object.clone(), 1, why);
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
