//! Read screen coordinates directly: window-relative mouse events become stale
//! when the application moves its own window. X11/XWayland only.
#[cfg(target_os = "linux")]
mod x11 {
    use ply_engine::prelude::miniquad::native::{linux_x11::libx11::Display, module::Module};
    use std::ffi::{c_char, c_int, c_uint, c_ulong};

    type Query = unsafe extern "C" fn(
        *mut Display,
        c_ulong,
        *mut c_ulong,
        *mut c_ulong,
        *mut c_int,
        *mut c_int,
        *mut c_int,
        *mut c_int,
        *mut c_uint,
    ) -> c_int;
    pub struct Pointer {
        display: *mut Display,
        root: c_ulong,
        query: Query,
        close: unsafe extern "C" fn(*mut Display) -> c_int,
        _library: Module,
    }
    impl Pointer {
        pub fn new() -> Option<Self> {
            if ply_engine::prelude::miniquad::window::is_wayland() {
                return None;
            }
            let library = Module::load("libX11.so.6").ok()?;
            let open: unsafe extern "C" fn(*const c_char) -> *mut Display =
                library.get_symbol("XOpenDisplay").ok()?;
            let root: unsafe extern "C" fn(*mut Display) -> c_ulong =
                library.get_symbol("XDefaultRootWindow").ok()?;
            let query = library.get_symbol("XQueryPointer").ok()?;
            let close = library.get_symbol("XCloseDisplay").ok()?;
            // Each symbol has the Xlib ABI declared above. This connection is
            // owned and used solely by the GUI thread; null means unavailable.
            let display = unsafe { open(std::ptr::null()) };
            if display.is_null() {
                return None;
            }
            Some(Self {
                display,
                root: unsafe { root(display) },
                query,
                close,
                _library: library,
            })
        }
        pub fn position(&self) -> Option<(i32, i32, bool)> {
            let (mut root, mut child) = (0, 0);
            let (mut x, mut y, mut local_x, mut local_y, mut mask) = (0, 0, 0, 0, 0);
            // All out-pointers are valid for this synchronous Xlib call.
            let ok = unsafe {
                (self.query)(
                    self.display,
                    self.root,
                    &mut root,
                    &mut child,
                    &mut x,
                    &mut y,
                    &mut local_x,
                    &mut local_y,
                    &mut mask,
                )
            };
            (ok != 0).then_some((x, y, mask & (1 << 8) != 0))
        }
    }
    impl Drop for Pointer {
        fn drop(&mut self) {
            // Close before unloading the library that owns this function.
            unsafe {
                (self.close)(self.display);
            }
        }
    }
}
#[cfg(target_os = "linux")]
pub use x11::Pointer;

#[cfg(not(target_os = "linux"))]
pub struct Pointer;
#[cfg(not(target_os = "linux"))]
impl Pointer {
    pub fn new() -> Option<Self> {
        None
    }
    pub fn position(&self) -> Option<(i32, i32, bool)> {
        None
    }
}
