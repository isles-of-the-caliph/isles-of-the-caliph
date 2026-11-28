//! In-process synthetic WM_DPICHANGED regression probe. This tests the backend,
//! not Windows monitor detection; real mixed-DPI monitor testing is still required.
#[cfg(not(windows))]
fn main() {
    eprintln!("This probe requires Windows (or Wine for synthetic-message checks).");
}
#[cfg(windows)]
fn main() {
    probe::run();
}
#[cfg(windows)]
mod probe {
    use ply_engine::prelude::miniquad::{self, EventHandler};
    use std::ffi::c_void;
    #[repr(C)]
    #[derive(Default)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetClientRect(window: *mut c_void, rect: *mut Rect) -> i32;
        fn GetWindowRect(window: *mut c_void, rect: *mut Rect) -> i32;
        fn GetWindowLongPtrW(window: *mut c_void, index: i32) -> isize;
        fn SendMessageW(window: *mut c_void, msg: u32, wparam: usize, lparam: isize) -> isize;
    }
    const CASES: [(u32, u32); 6] = [
        (96, 288),
        (120, 323),
        (144, 323),
        (192, 288),
        (120, 288),
        (96, 323),
    ];
    struct Probe {
        stage: usize,
        frame: u32,
        failures: u32,
    }
    impl EventHandler for Probe {
        fn update(&mut self) {
            let (dpi, height) = CASES[self.stage];
            let expected = (640 * dpi / 96, height * dpi / 96);
            let hwnd = miniquad::window::windows_hwnd();
            self.frame += 1;
            if self.frame == 1 {
                let (mut client, mut outer) = (Rect::default(), Rect::default());
                // The HWND belongs to this process, and all pointer arguments
                // remain live throughout the synchronous window-procedure call.
                unsafe {
                    assert_ne!(GetClientRect(hwnd, &mut client), 0);
                    assert_ne!(GetWindowRect(hwnd, &mut outer), 0);
                    let x = if self.stage.is_multiple_of(2) {
                        100
                    } else {
                        -200
                    };
                    let suggested = Rect {
                        left: x,
                        top: 80,
                        right: x + expected.0 as i32 + (outer.right - outer.left)
                            - (client.right - client.left),
                        bottom: 80 + expected.1 as i32 + (outer.bottom - outer.top)
                            - (client.bottom - client.top),
                    };
                    SendMessageW(
                        hwnd,
                        0x02e0,
                        (dpi | (dpi << 16)) as usize,
                        &suggested as *const _ as isize,
                    );
                }
                miniquad::window::set_window_size(expected.0, expected.1);
            }
            if self.frame == 10 {
                let mut client = Rect::default();
                // Read-only inspection of this probe's own window.
                let style = unsafe {
                    GetClientRect(hwnd, &mut client);
                    GetWindowLongPtrW(hwnd, -16)
                };
                let physical = (
                    (client.right - client.left) as u32,
                    (client.bottom - client.top) as u32,
                );
                let buffer = miniquad::window::screen_size();
                let scale = miniquad::window::dpi_scale();
                let pass = physical == expected
                    && buffer == (expected.0 as f32, expected.1 as f32)
                    && (scale - dpi as f32 / 96.).abs() < 0.0001
                    && style & (0x40000 | 0x10000) == 0;
                println!("{}: synthetic DPI {dpi}: client={physical:?}, framebuffer={buffer:?}, scale={scale}",if pass {"PASS"} else {"FAIL"});
                if !pass {
                    self.failures += 1;
                }
            }
            if self.frame == 20 {
                self.stage += 1;
                self.frame = 0;
                if self.stage == CASES.len() {
                    if self.failures > 0 {
                        std::process::exit(1);
                    }
                    miniquad::window::quit();
                }
            }
        }
        fn draw(&mut self) {}
    }
    pub fn run() {
        miniquad::start(
            miniquad::conf::Conf {
                window_title: "Isles DPI regression probe".into(),
                window_width: 640,
                window_height: 288,
                high_dpi: true,
                window_resizable: false,
                ..Default::default()
            },
            || {
                Box::new(Probe {
                    stage: 0,
                    frame: 0,
                    failures: 0,
                })
            },
        );
    }
}
