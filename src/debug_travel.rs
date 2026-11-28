//! Developer-only destinations, verified against native level names and entry markers.
//! This entire module is excluded from ordinary production builds.
pub const PAGE: i32 = 4;
pub const COMMAND: u32 = 6;
pub const COUNT: i32 = 8;
const NAMES: [[u8; 14]; 8] = [
    *b"Sadaqah Town\0\0",
    *b"City of Shifa\0",
    *b"Port Tahara\0\0\0",
    *b"Pirates Cove\0\0",
    *b"City of Ihsan\0",
    *b"City of Sih'ra",
    *b"Tauheed City\0\0",
    *b"Al-Hadid\0\0\0\0\0\0",
];
// Native ASCII filename constants: CITY_001,004,005,007,009,010,011,012.WMB.
const LEVELS: [u16; 8] = [
    0x4adc, 0x4b88, 0x4bdc, 0x4c48, 0x4ca0, 0x4d00, 0x4d64, 0x4dc4,
];
pub fn name(index: i32) -> *const i8 {
    NAMES
        .get(index as usize)
        .map_or(c"".as_ptr(), |name| name.as_ptr().cast())
}

/// # Safety
/// Must run on the game thread with the supported script image. Caller must
/// close the menu and avoid continuing with old entity/frame references afterward.
#[cfg_attr(isles_test, no_mangle)]
pub unsafe extern "C" fn debug_travel(base: *mut i8, index: i32) -> i32 {
    unsafe fn get(base: *mut i8, offset: usize) -> i32 {
        (base.add(offset) as *const i32).read_unaligned()
    }
    if !(0..COUNT).contains(&index)
        || get(base, 0x27eac) != 0
        || get(base, 0x26c10) == 0
        || get(base, 0x28680) <= 0
        || get(base, 0x2868c) != 0
        || get(base, 0x196690 - 0x45 + 12) != 0
    {
        return 0;
    }
    let clear = get(base, 0x160);
    let load = get(base, 0x614);
    if clear == 0 || load == 0 {
        return 0;
    }
    // Every listed city has a type-10 char_start with skill2=1. Non-door
    // arrival skips the native extra forward step; do not copy old coordinates.
    for offset in [0x29434, 0x2827c, 0x27eac] {
        (base.add(offset) as *mut i32).write_unaligned(1024);
    }
    (base.add(0x28534) as *mut i32).write_unaligned(0);
    core::mem::transmute::<i32, unsafe extern "C" fn()>(clear)();
    core::mem::transmute::<i32, unsafe extern "C" fn(*const i8)>(load)(
        base.add(0x30000 + LEVELS[index as usize] as usize),
    );
    1
}
