//! Free movement, collision, cursor capture and native input adapters.
//! Script values use signed 22.10 fixed point. State/Flight live in unaligned script storage.
use crate::shortcuts::isles_shortcuts;
use crate::types::*;
// Engine memory and patched instructions can be unaligned.
// All raw loads/stores preserve x86 unaligned access semantics.
extern "C" {
    fn isles_speed(p: *const IslesProfile) -> i32;
    fn isles_profile() -> *mut IslesProfile;
    fn isles_menu_visible() -> i32;
    fn isles_feature(feature: u32) -> i32;
}

pub const ISLES_MINIMAP_BELOW: IslesFeature = 64;
pub const ISLES_LIGHTING: IslesFeature = 32;
pub const ISLES_FLIGHT: IslesFeature = 16;
pub const ISLES_CURSOR_CAPTURE: IslesFeature = 8;
pub const ISLES_MENU_MOUSE: IslesFeature = 4;
pub const ISLES_MOUSE_LOOK: IslesFeature = 2;
pub const ISLES_FREE_MOVEMENT: IslesFeature = 1;

pub type var = i32;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct Vec_0 {
    pub x: var,
    pub y: var,
    pub z: var,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct State {
    pub magic: i32,
    pub enabled: i32,
    pub f8: i32,
    pub active: i32,
    pub pitch: i32,
    pub yaw: i32,
    pub entity: i32,
    pub light_down: i32,
    pub dx: i32,
    pub dy: i32,
    pub moved: i32,
    pub forward: i32,
    pub strafe: i32,
    pub collision: i32,
    pub hitx: i32,
    pub hity: i32,
    pub hitz: i32,
    pub distance: i32,
    pub left: i32,
    pub right: i32,
    pub mx: i32,
    pub my: i32,
    pub focused: i32,
    pub clipped: i32,
    pub click: i32,
    pub back: i32,
    pub ui_context: i32,
    pub use_down: i32,
    pub bump_timer: i32,
    pub door_result: i32,
    pub door_target: i32,
    pub frame: i32,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct Flight {
    pub magic: i32,
    pub entity: i32,
    pub down: i32,
    pub flying: i32,
    pub return_valid: i32,
    pub x: i32,
    pub y: i32,
    pub z: i32,
}
pub const S_quest_pan: i32 = 0x28efc;
pub const S_config_pan: i32 = 0x26878;
pub const S_window_focus: i32 = 0x2afb0;
pub const S_key_w: i32 = 0x27e50;
pub const S_key_s: i32 = 0x27df8;
pub const S_key_a: i32 = 0x27cb8;
pub const S_key_d: i32 = 0x27d1c;
pub const S_key_f8: i32 = 0x27d70;
pub const S_key_r: i32 = 0x27df0;
pub const S_key_space: i32 = 0x27e24;
pub const S_mouse_left: i32 = 0x2809c;
pub const S_mouse_right: i32 = 0x280c4;
pub const S_key_cuu: i32 = 0x27d18;
pub const S_key_cud: i32 = 0x27d0c;
pub const S_key_cul: i32 = 0x27d10;
pub const S_key_cur: i32 = 0x27d14;
pub const S_intro_pan: i32 = 0x273f4;
pub const S_key_equals: i32 = 0x27d3c;
pub const S_key_pgup: i32 = 0x27dd8;
pub const S_key_pgdn: i32 = 0x27dd4;

#[no_mangle]
pub extern "C" fn enemy_melee_range(mut dx: i32, mut dy: i32) -> i32 {
    if dx <= -(17408) || dx >= 17408 || dy <= -(17408) || dy >= 17408 {
        return 0;
    }
    ((dx as i64 * dx as i64 + dy as i64 * dy as i64) < 17408_i64 * 17408_i64) as i32
}
#[inline(never)]
unsafe extern "C" fn key(mut base: *mut i8, mut off: i32) -> i32 {
    (((base.offset(off as isize) as *mut *mut i32).read_unaligned()).read_unaligned() != 0) as i32
}
#[inline(never)]
unsafe extern "C" fn panel(mut base: *mut i8, mut off: i32) -> i32 {
    let mut p: *mut i32 = (base.offset(off as isize) as *mut *mut i32).read_unaligned();
    (!p.is_null() && ((p as *mut i8).offset(28_isize) as *mut i32).read_unaligned() & 16384 != 0)
        as i32
}
#[inline(never)]
unsafe extern "C" fn menu_context(mut base: *mut i8) -> i32 {
    ((base.offset(0x2803c_isize) as *mut i32).read_unaligned() != 0
        || (base.offset(0x275c0_isize) as *mut i32).read_unaligned() != 0
        || (base.offset(0x27f4c_isize) as *mut i32).read_unaligned() != 0
        || panel(base, S_quest_pan) != 0
        || panel(base, S_config_pan) != 0
        || panel(base, S_intro_pan) != 0
        || panel(base, 0x2688c) != 0
        || panel(base, 0x26890) != 0) as i32
}
unsafe extern "C" fn init_state(mut s: *mut State) {
    if ((s).read_unaligned()).magic == 0x43414c4d {
        return;
    }
    let mut p: *mut i32 = s as *mut i32;
    let mut i: i32 = 0;
    while i < ::core::mem::size_of::<State>() as i32 / 4 {
        core::ptr::write_unaligned(core::ptr::addr_of_mut!(*p.offset(i as isize)), 0);
        i += 1;
    }
    core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).magic), 0x43414c4d);
    core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).enabled), 1);
}
unsafe extern "C" fn hit_rows(
    mut x: i32,
    mut y: i32,
    mut left: i32,
    mut top: i32,
    mut width: i32,
    mut step: i32,
    mut height: i32,
    mut count: i32,
) -> i32 {
    if x < left || x >= left + width || y < top || y >= top + step * count {
        return 0;
    }
    if (y - top) % step < height {
        (y - top) / step + 1
    } else {
        0
    }
}
// Own balanced ShowCursor decrements while inside the focused client. Hiding
// visibility, rather than the shape, survives the engine's SetCursor calls.
static mut cursor_debt: i32 = 0;
unsafe fn cursor_visibility(base: *mut i8, hide: bool) {
    let address = (base.add(0x2639c) as *const i32).read_unaligned();
    if address == 0 {
        return;
    }
    let show: unsafe extern "stdcall" fn(i32) -> i32 = core::mem::transmute(address);
    if hide {
        if cursor_debt == 0 {
            loop {
                cursor_debt += 1;
                if show(0) < 0 {
                    break;
                }
            }
        }
    } else {
        while cursor_debt > 0 {
            show(1);
            cursor_debt -= 1;
        }
    }
}
// Drag input is sampled with the UI cursor, then consumed on the current
// player frame. Never retain/dereference a native frame across level changes.
static mut map_dragging: bool = false;
static mut map_ready: bool = false;
static mut map_size: (i32, i32) = (0, 0);
static mut map_delta: (i32, i32) = (0, 0);

#[cfg_attr(isles_test, no_mangle)]
unsafe extern "C" fn map_pan_frame(base: *mut i8, frame: *mut i8) {
    let (dx, dy) = map_delta;
    map_delta = (0, 0);
    if (dx == 0 && dy == 0)
        || (base.add(0x27f4c) as *const i32).read_unaligned() != 1024
        || (base.add(0x27eac) as *const i32).read_unaligned() != 0
    {
        return;
    }
    // Player routine +0x2c owns the native map_target entity (created at
    // 0x1f19da); keyboard map movement at 0x1923e9 edits its X/Y at +16/+20.
    let target = (frame.add(0x2c) as *const *mut i32).read_unaligned();
    if target.is_null() {
        return;
    }
    for (axis, delta) in [(0, -dx), (1, dy)] {
        let value = target
            .add(4 + axis)
            .read_unaligned()
            .saturating_add(delta * 1600);
        target.add(4 + axis).write_unaligned(value);
        // Native camera destination, also maintained after keyboard panning.
        (frame.add(0x20 + axis * 4) as *mut i32).write_unaligned(value);
    }
}

#[cfg_attr(isles_test, no_mangle)]
unsafe extern "C" fn ui_mouse(mut base: *mut i8) {
    let mut s: *mut State = base.offset(0x196600_isize).offset(-0x45_isize) as *mut State;
    init_state(s);
    let was_dragging = map_dragging;
    let was_ready = map_ready;
    map_dragging = false;
    map_ready = false;
    map_delta = (0, 0);
    core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).back), 0);
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!((*s).click),
        ((s).read_unaligned()).back,
    );
    let mut hwnd: i32 =
        ((base.offset(0x27308_isize) as *mut *mut i32).read_unaligned()).read_unaligned();
    let mut focused: i32 = (key(base, S_window_focus) != 0
        && hwnd != 0
        && ::core::mem::transmute::<isize, Option<unsafe extern "stdcall" fn() -> i32>>(
            (base.offset(0x25a18_isize) as *mut i32).read_unaligned() as isize,
        )
        .unwrap_unchecked()()
            == hwnd) as i32;
    let mut left: i32 = key(base, S_mouse_left);
    let mut right: i32 = key(base, S_mouse_right);
    if focused == 0 {
        cursor_visibility(base, false);
        if ((s).read_unaligned()).clipped != 0 {
            ::core::mem::transmute::<
                isize,
                Option<unsafe extern "stdcall" fn(*mut ::core::ffi::c_void) -> i32>,
            >((base.offset(0x25478_isize) as *mut i32).read_unaligned() as isize)
            .unwrap_unchecked()(::core::ptr::null_mut::<::core::ffi::c_void>());
        }
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).clipped), 0);
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).focused), 0);
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).left), left);
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).right), right);
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).active), 0);
        return;
    }
    let mut rect: [i32; 4] = [0; 4];
    let mut origin: [i32; 2] = [0, 0];
    let mut point: [i32; 2] = [0; 2];
    if ::core::mem::transmute::<
        isize,
        Option<unsafe extern "stdcall" fn(i32, *mut ::core::ffi::c_void) -> i32>,
    >((base.offset(0x25908_isize) as *mut i32).read_unaligned() as isize)
    .unwrap_unchecked()(hwnd, &raw mut rect as *mut i32 as *mut ::core::ffi::c_void)
        == 0
        || ::core::mem::transmute::<
            isize,
            Option<unsafe extern "stdcall" fn(i32, *mut ::core::ffi::c_void) -> i32>,
        >((base.offset(0x25474_isize) as *mut i32).read_unaligned() as isize)
        .unwrap_unchecked()(
            hwnd,
            &raw mut origin as *mut i32 as *mut ::core::ffi::c_void,
        ) == 0
    {
        return;
    }
    let mut width: i32 = rect[2_usize];
    let mut height: i32 = rect[3_usize];
    if width <= 0 || height <= 0 {
        return;
    }
    let mut context: i32 = menu_context(base);
    if (base.add(0x275c0) as *const i32).read_unaligned() != 0 {
        context = if panel(base, 0x26a74) != 0 || panel(base, 0x273d8) != 0 {
            3
        } else {
            2
        };
    }
    let mut capture: i32 = ((s).read_unaligned()).enabled;
    capture = (capture != 0 && isles_feature(ISLES_CURSOR_CAPTURE) != 0) as i32;
    if capture != 0 {
        rect[0_usize] += origin[0_usize];
        rect[1_usize] += origin[1_usize];
        rect[2_usize] += origin[0_usize];
        rect[3_usize] += origin[1_usize];
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*s).clipped),
            (::core::mem::transmute::<
                isize,
                Option<unsafe extern "stdcall" fn(*mut ::core::ffi::c_void) -> i32>,
            >((base.offset(0x25478_isize) as *mut i32).read_unaligned() as isize)
            .unwrap_unchecked()(&raw mut rect as *mut i32 as *mut ::core::ffi::c_void)
                != 0) as i32,
        );
    } else if ((s).read_unaligned()).clipped != 0 {
        ::core::mem::transmute::<
            isize,
            Option<unsafe extern "stdcall" fn(*mut ::core::ffi::c_void) -> i32>,
        >((base.offset(0x25478_isize) as *mut i32).read_unaligned() as isize)
        .unwrap_unchecked()(::core::ptr::null_mut::<::core::ffi::c_void>());
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).clipped), 0);
    }
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(**(base.offset(0x26b78_isize) as *mut *mut i32)),
        1024,
    );
    if context != 0 || ((s).read_unaligned()).enabled == 0 {
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(**(base.offset(0x280a8_isize) as *mut *mut i32)),
            2048,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(**(base.offset(0x280a0_isize) as *mut *mut i32)),
            (base.offset(0x2807c_isize) as *mut i32).read_unaligned(),
        );
    } else {
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(**(base.offset(0x280a8_isize) as *mut *mut i32)),
            0,
        );
    }
    if ::core::mem::transmute::<
        isize,
        Option<unsafe extern "stdcall" fn(*mut ::core::ffi::c_void) -> i32>,
    >((base.offset(0x2597c_isize) as *mut i32).read_unaligned() as isize)
    .unwrap_unchecked()(&raw mut point as *mut i32 as *mut ::core::ffi::c_void)
        == 0
    {
        return;
    }
    cursor_visibility(
        base,
        point[0] >= origin[0]
            && point[0] < origin[0] + width
            && point[1] >= origin[1]
            && point[1] < origin[1] + height,
    );
    let mut x: i32 = (point[0_usize] - origin[0_usize]) * 640 / width;
    let mut y: i32 = (point[1_usize] - origin[1_usize]) * 360 / height;
    if context != 0 || ((s).read_unaligned()).enabled == 0 {
        let mut pos: *mut Vec_0 =
            (base.offset(0x280b8_isize) as *mut *mut i32).read_unaligned() as *mut Vec_0;
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*pos).x),
            ((point[0_usize] - origin[0_usize] - 15) * 1024) as var,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*pos).y),
            ((point[1_usize] - origin[1_usize] - 16) * 1024) as var,
        );
    }
    let mut clicked: i32 = (left != 0
        && ((s).read_unaligned()).left == 0
        && ((s).read_unaligned()).focused != 0
        && context != 0
        && ((s).read_unaligned()).ui_context != 0) as i32;
    map_ready = (base.add(0x27f4c) as *const i32).read_unaligned() == 1024
        && (base.add(0x27f48) as *const i32).read_unaligned() == 0
        && (base.add(0x2803c) as *const i32).read_unaligned() == 0
        && (base.add(0x27eac) as *const i32).read_unaligned() == 0
        && isles_feature(ISLES_MENU_MOUSE) != 0
        && isles_menu_visible() == 0
        && (28..612).contains(&x)
        && (28..332).contains(&y);
    if map_ready && was_ready && map_size == (width, height) && left != 0 {
        map_dragging = clicked != 0 || was_dragging;
        if was_dragging {
            map_delta = (x - s.read_unaligned().mx, y - s.read_unaligned().my);
        }
    }
    map_size = (width, height);
    let mut moved: i32 = (x != ((s).read_unaligned()).mx
        || y != ((s).read_unaligned()).my
        || context != s.read_unaligned().ui_context
        || s.read_unaligned().focused == 0) as i32;
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!((*s).back),
        (right != 0
            && ((s).read_unaligned()).right == 0
            && ((s).read_unaligned()).focused != 0
            && context != 0
            && ((s).read_unaligned()).ui_context != 0) as i32,
    );
    core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).left), left);
    core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).right), right);
    core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).focused), 1);
    core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).ui_context), context);
    core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).mx), x);
    core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).my), y);
    if context == 0 {
        return;
    }
    if isles_feature(ISLES_MENU_MOUSE) == 0 || isles_menu_visible() != 0 {
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).back), 0);
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*s).click),
            ((s).read_unaligned()).back,
        );
        return;
    }
    let mut mode: i32 = (base.offset(0x2803c_isize) as *mut i32).read_unaligned() / 1024;
    let mut selection: i32 = 0;
    if panel(base, S_intro_pan) != 0 {
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).click), clicked);
        return;
    }
    if (base.offset(0x275c0_isize) as *mut i32).read_unaligned() != 0 && mode == 0 {
        // A dialog owns input until its native panel closes. Selection itself
        // calls native code that hides dialogs, so never hover through them.
        if context == 3 || (base.add(0x2ad9c) as *const i32).read_unaligned() != 0 {
            return;
        }
        let merchant = x >= 364
            && (base.add(0x28044) as *const i32).read_unaligned() != 0
            && panel(base, 0x2804c) != 0;
        let origin = if merchant { 364 } else { 31 };
        // Include grid seams: every pixel inside the grid belongs to a cell.
        let col = hit_rows(y, x, 31, origin, 246, 41, 41, 6);
        let row = hit_rows(x, y, origin, 31, 246, 41, 41, 6);
        if col != 0 && row != 0 && (moved != 0 || clicked != 0) {
            (base.add(0x2907c) as *mut i32).write_unaligned((origin + (col - 1) * 41) * 1024);
            (base.add(0x29080) as *mut i32).write_unaligned((31 + (row - 1) * 41) * 1024);
            (base.add(0x29084) as *mut i32)
                .write_unaligned(((row - 1) * 6 + col + if merchant { 36 } else { 0 }) * 1024);
            core::mem::transmute::<i32, unsafe extern "C" fn(i32, i32, i32, i32, i32, i32)>(
                (base.add(0x5d0) as *const i32).read_unaligned(),
            )(0, 0, 0, 0, 0, 0);
        }
        core::ptr::addr_of_mut!((*s).click)
            .write_unaligned((clicked != 0 && col != 0 && row != 0) as i32);
        return;
    }
    if panel(base, S_config_pan) != 0 {
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).click), clicked);
        return;
    }
    if mode == 1 {
        selection = hit_rows(x, y, 154, 155, 332, 27, 23, 5);
        if selection == 3 && (base.offset(0x272e0_isize) as *mut i32).read_unaligned() == 0 {
            selection = 0;
        }
    } else if mode == 2 || mode == 3 {
        selection = hit_rows(x, y, 226, 123, 187, 23, 21, 5);
    } else if mode == 4 {
        selection = hit_rows(x, y, 67, 98, 247, 20, 19, 6);
        let mut rightrow: i32 = hit_rows(x, y, 315, 98, 252, 20, 19, 5);
        if rightrow != 0 {
            selection = rightrow + 6;
        }
    } else if mode == 6 {
        selection = hit_rows(x, y, 67, 88, 247, 20, 19, 8);
        let mut rightrow_0: i32 = hit_rows(x, y, 315, 88, 252, 20, 19, 8);
        if rightrow_0 != 0 {
            selection = rightrow_0 + 8;
        }
    } else if mode == 7 {
        selection = hit_rows(x, y, 67, 98, 500, 20, 19, 2);
    }
    if selection != 0 && (moved != 0 || clicked != 0) {
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(*(base.offset(0x28038_isize) as *mut i32)),
            selection * 1024,
        );
        ::core::mem::transmute::<isize, Option<unsafe extern "C" fn() -> ()>>(
            (base.offset(0x598_isize) as *mut i32).read_unaligned() as isize,
        )
        .unwrap_unchecked()();
    }
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!((*s).click),
        (clicked != 0 && selection != 0) as i32,
    );
}
pub const WALK_FLAGS: u32 = (262156_u32 | 0x80000_u32 | 0x200000_u32) << 10;
pub const FLOOR_FLAGS: u32 = (1_u32 | 4_u32 | 8_u32 | 0x80000_u32 | 0x200000_u32) << 10;
unsafe extern "C" fn clear_ray(mut base: *mut i8, mut from: Vec_0, mut to: Vec_0) -> i32 {
    let mut distance: i32 =
        ::core::mem::transmute::<
            isize,
            Option<unsafe extern "C" fn(*mut Vec_0, *mut Vec_0, i32) -> i32>,
        >((base.offset(0x267b4_isize) as *mut i32).read_unaligned() as isize)
        .unwrap_unchecked()(&raw mut from, &raw mut to, FLOOR_FLAGS as i32);
    if distance <= 0 {
        return 1;
    }
    let mut hit: *mut i8 = ((base.offset(0x27368_isize) as *mut *mut i32).read_unaligned()
        as *mut *mut i8)
        .read_unaligned();
    let mut surface: *mut i8 = if !hit.is_null() {
        (hit.offset(84_isize) as *mut *mut i8).read_unaligned()
    } else {
        ::core::ptr::null_mut::<i8>()
    };
    let mut type_0: i32 = if !surface.is_null() {
        (surface.offset(148_isize) as *mut i32).read_unaligned()
    } else {
        0
    };
    (type_0 == 3072 || type_0 == 5120) as i32
}
#[cfg_attr(isles_test, no_mangle)]
unsafe extern "C" fn clear_hull(mut base: *mut i8, mut x: i32, mut y: i32, mut z: i32) -> i32 {
    let mut h: i32 = 1024;
    while h <= 7168 {
        let mut from: Vec_0 = Vec_0 {
            x: x as var,
            y: y as var,
            z: z as var + h as var,
        };
        let mut i: i32 = 0;
        while i < 8 {
            let mut dx: i32 = if i < 2 {
                if i != 0 {
                    1280
                } else {
                    -(1280)
                }
            } else if i < 4 {
                0
            } else if i & 1 != 0 {
                1280
            } else {
                -(1280)
            };
            let mut dy: i32 = if i < 2 {
                0
            } else if i < 4 {
                if i == 3 {
                    1280
                } else {
                    -(1280)
                }
            } else if i & 2 != 0 {
                1280
            } else {
                -(1280)
            };
            let mut to: Vec_0 = Vec_0 {
                x: x as var + dx as var,
                y: y as var + dy as var,
                z: z as var + h as var,
            };
            if clear_ray(base, from, to) == 0 {
                return 0;
            }
            i += 1;
        }
        h += 3072;
    }
    1
}
#[cfg_attr(isles_test, no_mangle)]
unsafe extern "C" fn floor_height(
    mut base: *mut i8,
    mut x: i32,
    mut y: i32,
    mut z: i32,
    mut height: *mut i32,
) -> i32 {
    let mut from: Vec_0 = Vec_0 {
        x: x as var,
        y: y as var,
        z: z as var + 8192 as var,
    };
    let mut to: Vec_0 = Vec_0 {
        x: x as var,
        y: y as var,
        z: z as var - 16384 as var,
    };
    let mut distance: i32 =
        ::core::mem::transmute::<
            isize,
            Option<unsafe extern "C" fn(*mut Vec_0, *mut Vec_0, i32) -> i32>,
        >((base.offset(0x267b4_isize) as *mut i32).read_unaligned() as isize)
        .unwrap_unchecked()(&raw mut from, &raw mut to, FLOOR_FLAGS as i32);
    let mut result: *mut i8 = ((base.offset(0x27368_isize) as *mut *mut i32).read_unaligned()
        as *mut *mut i8)
        .read_unaligned();
    let mut surface: *mut i32 = if !result.is_null() {
        (result.offset(84_isize) as *mut *mut i32).read_unaligned()
    } else {
        ::core::ptr::null_mut::<i32>()
    };
    if distance <= 0 || surface.is_null() {
        return 0;
    }
    let mut type_0: i32 = ((surface as *mut i8).offset(148_isize) as *mut i32).read_unaligned();
    if type_0 != 3 * 1024 && type_0 != 5 * 1024 {
        return 0;
    }
    let mut target: *mut Vec_0 =
        (base.offset(0x2a630_isize) as *mut *mut i32).read_unaligned() as *mut Vec_0;
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*height),
        ((target).read_unaligned()).z,
    );
    1
}
#[cfg_attr(isles_test, no_mangle)]
unsafe extern "C" fn recover_corner(mut base: *mut i8, mut ent: *mut i32) -> i32 {
    if clear_hull(
        base,
        ((ent as *mut i8).offset(16_isize) as *mut i32).read_unaligned(),
        ((ent as *mut i8).offset(20_isize) as *mut i32).read_unaligned(),
        ((ent as *mut i8).offset(24_isize) as *mut i32).read_unaligned(),
    ) != 0
    {
        return 1;
    }
    let mut radius: i32 = 512;
    while radius <= 2048 {
        let mut i: i32 = 0;
        while i < 8 {
            let mut dx: i32 = if i < 2 {
                if i != 0 {
                    radius
                } else {
                    -radius
                }
            } else if i < 4 {
                0
            } else if i & 1 != 0 {
                radius
            } else {
                -radius
            };
            let mut dy: i32 = if i < 2 {
                0
            } else if i < 4 {
                if i == 3 {
                    radius
                } else {
                    -radius
                }
            } else if i & 2 != 0 {
                radius
            } else {
                -radius
            };
            let mut x: i32 = ((ent as *mut i8).offset(16_isize) as *mut i32).read_unaligned() + dx;
            let mut y: i32 = ((ent as *mut i8).offset(20_isize) as *mut i32).read_unaligned() + dy;
            let mut z: i32 = ((ent as *mut i8).offset(24_isize) as *mut i32).read_unaligned();
            let mut from: Vec_0 = Vec_0 {
                x: ((ent as *mut i8).offset(16_isize) as *mut i32).read_unaligned(),
                y: ((ent as *mut i8).offset(20_isize) as *mut i32).read_unaligned(),
                z: ((ent as *mut i8).offset(24_isize) as *mut i32).read_unaligned() + 4096 as var,
            };
            let mut to: Vec_0 = Vec_0 {
                x: x as var,
                y: y as var,
                z: z as var + 4096 as var,
            };
            if clear_ray(base, from, to) != 0
                && floor_height(base, x, y, z, &raw mut z) != 0
                && clear_hull(base, x, y, z) != 0
            {
                core::ptr::write_unaligned(
                    core::ptr::addr_of_mut!(*((ent as *mut i8).offset(16_isize) as *mut i32)),
                    x,
                );
                core::ptr::write_unaligned(
                    core::ptr::addr_of_mut!(*((ent as *mut i8).offset(20_isize) as *mut i32)),
                    y,
                );
                core::ptr::write_unaligned(
                    core::ptr::addr_of_mut!(*((ent as *mut i8).offset(24_isize) as *mut i32)),
                    z,
                );
                return 1;
            }
            i += 1;
        }
        radius += 512;
    }
    0
}
#[cfg_attr(isles_test, no_mangle)]
unsafe extern "C" fn walk_axis(
    mut base: *mut i8,
    mut ent: *mut i32,
    mut axis: Vec_0,
    mut collision: *mut i32,
) {
    if axis.x == 0 && axis.y == 0 {
        return;
    }
    let mut x: i32 = ((ent as *mut i8).offset(16_isize) as *mut i32).read_unaligned();
    let mut y: i32 = ((ent as *mut i8).offset(20_isize) as *mut i32).read_unaligned();
    let mut z: i32 = ((ent as *mut i8).offset(24_isize) as *mut i32).read_unaligned();
    let mut ground: i32 = 0;
    if floor_height(base, x + axis.x, y + axis.y, z, &raw mut ground) != 0 {
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(*((ent as *mut i8).offset(24_isize) as *mut i32)),
            ground,
        );
    }
    let mut lead_x: i32 = x
        + axis.x
        + (if axis.x > 0 {
            1280
        } else {
            if axis.x < 0 {
                -(1280)
            } else {
                0
            }
        });
    let mut lead_y: i32 = y
        + axis.y
        + (if axis.y > 0 {
            1280
        } else {
            if axis.y < 0 {
                -(1280)
            } else {
                0
            }
        });
    if floor_height(base, lead_x, lead_y, z, &raw mut ground) != 0
        && ground > ((ent as *mut i8).offset(24_isize) as *mut i32).read_unaligned()
        && ground - z <= 8192
        && clear_hull(base, x, y, ground) != 0
    {
        let mut head: Vec_0 = Vec_0 {
            x: x as var,
            y: y as var,
            z: z as var + 7168 as var,
        };
        let mut raised: Vec_0 = Vec_0 {
            x: x as var,
            y: y as var,
            z: ground as var + 7168 as var,
        };
        if clear_ray(base, head, raised) != 0 {
            core::ptr::write_unaligned(
                core::ptr::addr_of_mut!(*((ent as *mut i8).offset(24_isize) as *mut i32)),
                ground,
            );
        }
    }
    ::core::mem::transmute::<
        isize,
        Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut Vec_0, *mut Vec_0, i32) -> i32>,
    >((base.offset(0x267a4_isize) as *mut i32).read_unaligned() as isize)
    .unwrap_unchecked()(
        ent as *mut ::core::ffi::c_void,
        ::core::ptr::null_mut::<Vec_0>(),
        &raw mut axis,
        WALK_FLAGS as i32,
    );
    let mut hit: i32 =
        ((base.offset(0x2afcc_isize) as *mut *mut i32).read_unaligned()).read_unaligned();
    if hit != 0 {
        core::ptr::write_unaligned(core::ptr::addr_of_mut!(*collision), hit);
    }
    let mut progress: i64 = (((ent as *mut i8).offset(16_isize) as *mut i32).read_unaligned() - x)
        as i64
        * axis.x as i64
        + (((ent as *mut i8).offset(20_isize) as *mut i32).read_unaligned() - y) as i64
            * axis.y as i64;
    if progress > 0_i64
        && floor_height(
            base,
            ((ent as *mut i8).offset(16_isize) as *mut i32).read_unaligned(),
            ((ent as *mut i8).offset(20_isize) as *mut i32).read_unaligned(),
            z,
            &raw mut ground,
        ) != 0
    {
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(*((ent as *mut i8).offset(24_isize) as *mut i32)),
            ground,
        );
    }
    if progress <= 0_i64
        || clear_hull(
            base,
            ((ent as *mut i8).offset(16_isize) as *mut i32).read_unaligned(),
            ((ent as *mut i8).offset(20_isize) as *mut i32).read_unaligned(),
            ((ent as *mut i8).offset(24_isize) as *mut i32).read_unaligned(),
        ) == 0
    {
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(*((ent as *mut i8).offset(16_isize) as *mut i32)),
            x,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(*((ent as *mut i8).offset(20_isize) as *mut i32)),
            y,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(*((ent as *mut i8).offset(24_isize) as *mut i32)),
            z,
        );
    }
}
unsafe extern "C" fn toggle_flight(mut base: *mut i8, mut ent: *mut i32) {
    let mut f: *mut Flight = base.offset(0x196690_isize).offset(-0x45_isize) as *mut Flight;
    if ((f).read_unaligned()).flying == 0 {
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*f).return_valid),
            clear_hull(
                base,
                ((ent as *mut i8).offset(16_isize) as *mut i32).read_unaligned(),
                ((ent as *mut i8).offset(20_isize) as *mut i32).read_unaligned(),
                ((ent as *mut i8).offset(24_isize) as *mut i32).read_unaligned(),
            ),
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*f).x),
            ((ent as *mut i8).offset(16_isize) as *mut i32).read_unaligned(),
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*f).y),
            ((ent as *mut i8).offset(20_isize) as *mut i32).read_unaligned(),
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*f).z),
            ((ent as *mut i8).offset(24_isize) as *mut i32).read_unaligned(),
        );
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*f).flying), 1);
        return;
    }
    let mut from: Vec_0 = Vec_0 {
        x: ((ent as *mut i8).offset(16_isize) as *mut i32).read_unaligned(),
        y: ((ent as *mut i8).offset(20_isize) as *mut i32).read_unaligned(),
        z: ((ent as *mut i8).offset(24_isize) as *mut i32).read_unaligned() + 8192 as var,
    };
    let mut to: Vec_0 = Vec_0 {
        x: ((ent as *mut i8).offset(16_isize) as *mut i32).read_unaligned(),
        y: ((ent as *mut i8).offset(20_isize) as *mut i32).read_unaligned(),
        z: ((ent as *mut i8).offset(24_isize) as *mut i32).read_unaligned() - 524288 as var,
    };
    let mut distance: i32 =
        ::core::mem::transmute::<
            isize,
            Option<unsafe extern "C" fn(*mut Vec_0, *mut Vec_0, i32) -> i32>,
        >((base.offset(0x267b4_isize) as *mut i32).read_unaligned() as isize)
        .unwrap_unchecked()(&raw mut from, &raw mut to, FLOOR_FLAGS as i32);
    let mut hit: *mut i8 = ((base.offset(0x27368_isize) as *mut *mut i32).read_unaligned()
        as *mut *mut i8)
        .read_unaligned();
    let mut surface: *mut i8 = if !hit.is_null() {
        (hit.offset(84_isize) as *mut *mut i8).read_unaligned()
    } else {
        ::core::ptr::null_mut::<i8>()
    };
    let mut ground: i32 = (((base.offset(0x2a630_isize) as *mut *mut i32).read_unaligned()
        as *mut Vec_0)
        .read_unaligned())
    .z;
    if distance > 0
        && !surface.is_null()
        && ((surface.offset(148_isize) as *mut i32).read_unaligned() == 3072
            || (surface.offset(148_isize) as *mut i32).read_unaligned() == 5120)
        && clear_hull(
            base,
            ((ent as *mut i8).offset(16_isize) as *mut i32).read_unaligned(),
            ((ent as *mut i8).offset(20_isize) as *mut i32).read_unaligned(),
            ground,
        ) != 0
    {
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(*((ent as *mut i8).offset(24_isize) as *mut i32)),
            ground,
        );
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*f).flying), 0);
    } else if ((f).read_unaligned()).return_valid != 0
        && clear_hull(
            base,
            ((f).read_unaligned()).x,
            ((f).read_unaligned()).y,
            ((f).read_unaligned()).z,
        ) != 0
    {
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(*((ent as *mut i8).offset(16_isize) as *mut i32)),
            ((f).read_unaligned()).x,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(*((ent as *mut i8).offset(20_isize) as *mut i32)),
            ((f).read_unaligned()).y,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(*((ent as *mut i8).offset(24_isize) as *mut i32)),
            ((f).read_unaligned()).z,
        );
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*f).flying), 0);
    }
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*(base.offset(0x267f4_isize) as *mut i32)),
        1024,
    );
}
#[cfg_attr(isles_test, no_mangle)]
unsafe extern "C" fn cross_door(mut base: *mut i8, mut s: *mut State, mut ent: *mut i32) -> i32 {
    let mut door: *mut i8 = ((s).read_unaligned()).door_target as *mut i8;
    if (base.offset(0x26c10_isize) as *mut *mut i32).read_unaligned() != ent
        || (base.offset(0x27eac_isize) as *mut i32).read_unaligned() != 0
        || ((s).read_unaligned()).door_result != 4096
        || door.is_null()
        || (door.offset(148_isize) as *mut i32).read_unaligned() != 2048
        || (door.offset(152_isize) as *mut i32).read_unaligned() != 0
            && (door.offset(152_isize) as *mut i32).read_unaligned() != 1024
    {
        return 0;
    }
    let mut normal: Vec_0 = Vec_0 {
        x: 1024 as var,
        y: 0 as var,
        z: 0 as var,
    };
    let mut angle: Vec_0 = Vec_0 {
        x: (door.offset(28_isize) as *mut i32).read_unaligned(),
        y: 0 as var,
        z: 0 as var,
    };
    ::core::mem::transmute::<isize, Option<unsafe extern "C" fn(*mut Vec_0, *mut Vec_0) -> ()>>(
        (base.offset(0x2aea8_isize) as *mut i32).read_unaligned() as isize,
    )
    .unwrap_unchecked()(&raw mut normal, &raw mut angle);
    let mut x: i32 = (door.offset(16_isize) as *mut i32).read_unaligned();
    let mut y: i32 = (door.offset(20_isize) as *mut i32).read_unaligned();
    let mut side: i32 = (((((ent as *mut i8).offset(16_isize) as *mut i32).read_unaligned() - x)
        as i64
        * normal.x as i64
        + (((ent as *mut i8).offset(20_isize) as *mut i32).read_unaligned() - y) as i64
            * normal.y as i64)
        / 1024_i64) as i32;
    let mut across: i32 = if side < 0 { 8192 } else { -(8192) };
    let mut next_x: i32 = ((ent as *mut i8).offset(16_isize) as *mut i32).read_unaligned()
        + (across - side) * normal.x / 1024;
    let mut next_y: i32 = ((ent as *mut i8).offset(20_isize) as *mut i32).read_unaligned()
        + (across - side) * normal.y / 1024;
    let mut ground: i32 = ((ent as *mut i8).offset(24_isize) as *mut i32).read_unaligned();
    if floor_height(
        base,
        next_x,
        next_y,
        ((ent as *mut i8).offset(24_isize) as *mut i32).read_unaligned(),
        &raw mut ground,
    ) == 0
        || clear_hull(base, next_x, next_y, ground) == 0
    {
        return 0;
    }
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*((ent as *mut i8).offset(16_isize) as *mut i32)),
        next_x,
    );
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*((ent as *mut i8).offset(20_isize) as *mut i32)),
        next_y,
    );
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*((ent as *mut i8).offset(24_isize) as *mut i32)),
        ground,
    );
    ::core::mem::transmute::<isize, Option<unsafe extern "C" fn() -> ()>>(
        (base.offset(0x258_isize) as *mut i32).read_unaligned() as isize,
    )
    .unwrap_unchecked()();
    ::core::mem::transmute::<isize, Option<unsafe extern "C" fn(i32) -> ()>>(
        (base.offset(0x6d8_isize) as *mut i32).read_unaligned() as isize,
    )
    .unwrap_unchecked()((base.offset(0x280ec_isize) as *mut i32).read_unaligned());
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*(base.offset(0x267f4_isize) as *mut i32)),
        1024,
    );
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*(base.offset(0x28f58_isize) as *mut i32)),
        1024,
    );
    1
}
unsafe extern "C" fn lighting(mut base: *mut i8, mut inside: i32) {
    ::core::mem::transmute::<isize, Option<unsafe extern "C" fn(i32) -> ()>>(
        (base.offset(0x46c_isize) as *mut i32).read_unaligned() as isize,
    )
    .unwrap_unchecked()(inside + 1024);
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*(base.offset(0x267f4_isize) as *mut i32)),
        1024,
    );
}
#[cfg_attr(isles_test, no_mangle)]
unsafe extern "C" fn world_interaction(
    mut base: *mut i8,
    mut s: *mut State,
    mut ent: *mut i32,
) -> i32 {
    let mut before: i32 = (base.offset(0x273e4_isize) as *mut i32).read_unaligned();
    core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).door_target), 0);
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!((*s).door_result),
        ::core::mem::transmute::<isize, Option<unsafe extern "C" fn(i32, i32) -> i32>>(
            (base.offset(0x1b0_isize) as *mut i32).read_unaligned() as isize,
        )
        .unwrap_unchecked()(((s).read_unaligned()).yaw, 0),
    );
    let mut crossed: i32 = cross_door(base, s, ent);
    if crossed == 0
        && (base.offset(0x26c10_isize) as *mut *mut i32).read_unaligned() == ent
        && (base.offset(0x27eac_isize) as *mut i32).read_unaligned() == 0
        && ((s).read_unaligned()).door_result == 4096
        && ((s).read_unaligned()).door_target != 0
        && ((((s).read_unaligned()).door_target as *mut i8).offset(152_isize) as *mut i32)
            .read_unaligned()
            == 1024
        && (base.offset(0x273e4_isize) as *mut i32).read_unaligned() != before
    {
        lighting(base, before);
    }
    crossed
}
// Shared explicit-use dispatch for free and native movement. Never sets the
// native attack/action input: R may open/advance context or use a world object.
#[inline(never)]
unsafe fn interact_only(base: *mut i8, s: *mut State, ent: *mut i32, frame: *mut i8) {
    if (base.offset(0x268d4_isize) as *mut i32).read_unaligned() != 0
        && (base.offset(0x26884_isize) as *mut i32).read_unaligned() != 0
    {
        ::core::mem::transmute::<isize, Option<unsafe extern "C" fn() -> ()>>(
            (base.offset(0x26c_isize) as *mut i32).read_unaligned() as isize,
        )
        .unwrap_unchecked()();
    } else if (base.offset(0x268d4_isize) as *mut i32).read_unaligned() == 0
        && world_interaction(base, s, ent) != 0
    {
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(*(frame.offset(0x18_isize) as *mut i32)),
            1024,
        );
    }
}
#[no_mangle]
/// # Safety
/// Call only on the game thread. `base` must address the supported, initialized
/// script image, with valid engine objects and function imports at its known offsets.
/// No Rust references may alias engine memory modified by this call or its callbacks.
/// `frame` must be the writable saved-register frame for the corresponding
/// assembly hook; null is allowed only for entry paths that do not access it.
pub unsafe extern "C" fn controller(mut base: *mut i8, mut frame: *mut i8) {
    let mut s: *mut State = base.offset(0x196600_isize).offset(-0x45_isize) as *mut State;
    let mut config: *mut i32 = base.offset(0x196680_isize).offset(-0x45_isize) as *mut i32;
    let mut sensitivity: i32 = (config.offset(0_isize)).read_unaligned();
    let mut speed_setting: i32 = (config.offset(1_isize)).read_unaligned();
    let mut invert: i32 = (config.offset(2_isize)).read_unaligned();
    if !(1..=2000).contains(&sensitivity) {
        sensitivity = 180;
    }
    if !(64..=8192).contains(&speed_setting) {
        speed_setting = 2048;
    }
    let mut profile: *mut IslesProfile = isles_profile();
    sensitivity = ((profile).read_unaligned()).settings.sensitivity_milli;
    speed_setting = isles_speed(profile) * 64 / 1000;
    invert = ((profile).read_unaligned()).settings.invert_y;
    let mut free_move: i32 = isles_feature(ISLES_FREE_MOVEMENT);
    let mut mouse_look: i32 = free_move;
    static mut native_entity: i32 = 0;
    let mut ent: *mut i32 = (base.offset(0x26c10_isize) as *mut *mut i32).read_unaligned();
    let mut cam: *mut i32 = ((base.offset(0x267c0_isize) as *mut *mut i32).read_unaligned()
        as *mut *mut i32)
        .read_unaligned();
    init_state(s);
    map_pan_frame(base, frame);
    core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).frame), frame as i32);
    let mut flight: *mut Flight = base.offset(0x196690_isize).offset(-0x45_isize) as *mut Flight;
    if ((flight).read_unaligned()).magic != 0x464c5931
        || ((flight).read_unaligned()).entity != ent as i32
    {
        let mut p: *mut i32 = flight as *mut i32;
        let mut i: i32 = 0;
        while i < 8 {
            core::ptr::write_unaligned(core::ptr::addr_of_mut!(*p.offset(i as isize)), 0);
            i += 1;
        }
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*flight).magic), 0x464c5931);
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*flight).entity), ent as i32);
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*flight).down),
            key(base, S_key_equals),
        );
    }
    let mut equals: i32 = key(
        base,
        isles_shortcuts[((isles_profile()).read_unaligned()).settings.flight_key as usize].offset(),
    );
    let mut fly_press: i32 = (equals != 0 && ((flight).read_unaligned()).down == 0) as i32;
    core::ptr::write_unaligned(core::ptr::addr_of_mut!((*flight).down), equals);
    if (base.offset(0x27eac_isize) as *mut i32).read_unaligned() != 0 {
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*flight).flying), 0);
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*flight).return_valid), 0);
    }
    if ent.is_null() || (base.offset(0x27eac_isize) as *mut i32).read_unaligned() != 0 {
        native_entity = 0;
    }
    let mut f8: i32 = key(base, S_key_f8);
    if f8 != 0 && ((s).read_unaligned()).f8 == 0 {
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*s).enabled),
            (((s).read_unaligned()).enabled == 0) as i32,
        );
    }
    core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).f8), f8);
    let mut active: i32 = (!ent.is_null()
        && !cam.is_null()
        && ((s).read_unaligned()).enabled != 0
        && ((base.offset(0x2afb0_isize) as *mut *mut i32).read_unaligned()).read_unaligned() != 0
        && (base.offset(0x27eac_isize) as *mut i32).read_unaligned() == 0
        && (base.offset(0x28680_isize) as *mut i32).read_unaligned() > 0
        && menu_context(base) == 0) as i32;
    let mut light: i32 = key(
        base,
        isles_shortcuts[((isles_profile()).read_unaligned()).settings.lighting_key as usize]
            .offset(),
    );
    let mut light_press: i32 = (light != 0 && ((s).read_unaligned()).light_down == 0) as i32;
    core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).light_down), light);
    if active == 0 {
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).active), 0);
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*s).use_down),
            (key(base, S_key_r) != 0
                || key(base, S_mouse_left) != 0
                || (base.offset(0x2adb4_isize) as *mut i32).read_unaligned() != 0)
                as i32,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(**(base.offset(0x280a8_isize) as *mut *mut i32)),
            2048,
        );
        return;
    }
    fly_press = (fly_press != 0 && free_move != 0) as i32;
    if light_press != 0 {
        lighting(
            base,
            if (base.offset(0x273e4_isize) as *mut i32).read_unaligned() != 0 {
                0
            } else {
                1024
            },
        );
    }
    if free_move == 0 {
        if native_entity != ent as i32 {
            let mut yaw: i32 =
                ((ent as *mut i8).offset(28_isize) as *mut i32).read_unaligned() % (360 * 1024);
            if yaw < 0 {
                yaw += 360 * 1024;
            }
            if (base.offset(0x2868c_isize) as *mut i32).read_unaligned() == 0 {
                core::ptr::write_unaligned(
                    core::ptr::addr_of_mut!(*((ent as *mut i8).offset(28_isize) as *mut i32)),
                    (yaw + 45 * 1024) / (90 * 1024) % 4 * 90 * 1024,
                );
            }
            core::ptr::write_unaligned(
                core::ptr::addr_of_mut!(*((cam as *mut i8).offset(52_isize) as *mut i32)),
                ((ent as *mut i8).offset(28_isize) as *mut i32).read_unaligned(),
            );
            core::ptr::write_unaligned(
                core::ptr::addr_of_mut!(*((cam as *mut i8).offset(56_isize) as *mut i32)),
                0,
            );
            core::ptr::write_unaligned(
                core::ptr::addr_of_mut!(*((cam as *mut i8).offset(60_isize) as *mut i32)),
                0,
            );
            native_entity = ent as i32;
        }
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).active), 0);
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).pitch), 0);
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*s).yaw),
            ((ent as *mut i8).offset(28_isize) as *mut i32).read_unaligned(),
        );
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).distance), 0);
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).collision), 0);
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*s).moved),
            ((s).read_unaligned()).collision,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*s).strafe),
            ((s).read_unaligned()).moved,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*s).forward),
            ((s).read_unaligned()).strafe,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*s).dy),
            ((s).read_unaligned()).forward,
        );
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).dx), ((s).read_unaligned()).dy);
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).bump_timer), 0);
        if key(base, S_key_r) != 0
            && (*s).use_down == 0
            && (base.add(0x2868c) as *const i32).read_unaligned() == 0
        {
            interact_only(base, s, ent, frame);
        }
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*s).use_down),
            (key(base, S_key_r) != 0
                || key(base, S_mouse_left) != 0
                || (base.offset(0x2adb4_isize) as *mut i32).read_unaligned() != 0)
                as i32,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(**(base.offset(0x280a8_isize) as *mut *mut i32)),
            2048,
        );
        return;
    }
    native_entity = 0;
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(**(base.offset(0x26b78_isize) as *mut *mut i32)),
        1024,
    );
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(**(base.offset(0x280a8_isize) as *mut *mut i32)),
        0,
    );
    if ((s).read_unaligned()).active == 0 || ((s).read_unaligned()).entity != ent as i32 {
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*s).yaw),
            ((ent as *mut i8).offset(28_isize) as *mut i32).read_unaligned(),
        );
        if ((s).read_unaligned()).entity != ent as i32 {
            core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).pitch), 0);
            core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).distance), 0);
        }
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).entity), ent as i32);
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).active), 1);
    } else if mouse_look != 0 {
        let mut mouse: *mut Vec_0 =
            (base.offset(0x28050_isize) as *mut *mut i32).read_unaligned() as *mut Vec_0;
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*s).dx),
            ((mouse).read_unaligned()).x,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*s).dy),
            ((mouse).read_unaligned()).y,
        );
        if ((mouse).read_unaligned()).x < 1024000 && ((mouse).read_unaligned()).x > -(1024000) {
            {
                let address = core::ptr::addr_of_mut!((*s).yaw);
                core::ptr::write_unaligned(
                    address,
                    (address).read_unaligned() - ((mouse).read_unaligned()).x * sensitivity / 1000,
                );
            };
        }
        if ((mouse).read_unaligned()).y < 1024000 && ((mouse).read_unaligned()).y > -(1024000) {
            {
                let address = core::ptr::addr_of_mut!((*s).pitch);
                core::ptr::write_unaligned(
                    address,
                    (address).read_unaligned()
                        + (if invert == 1 { 1 } else { -(1) })
                            * (((mouse).read_unaligned()).y * sensitivity / 1000),
                );
            };
        }
        {
            let address = core::ptr::addr_of_mut!((*s).yaw);
            core::ptr::write_unaligned(address, (address).read_unaligned() % (360 * 1024));
        };
        if ((s).read_unaligned()).yaw < 0 {
            {
                let address = core::ptr::addr_of_mut!((*s).yaw);
                core::ptr::write_unaligned(address, (address).read_unaligned() + 360 * 1024);
            };
        }
        let mut limit: i32 = 80;
        limit = ((profile).read_unaligned()).settings.pitch_limit;
        if ((s).read_unaligned()).pitch > limit * 1024 {
            core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).pitch), limit * 1024);
        }
        if ((s).read_unaligned()).pitch < -limit * 1024 {
            core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).pitch), -limit * 1024);
        }
    }
    if mouse_look == 0 {
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*s).yaw),
            ((ent as *mut i8).offset(28_isize) as *mut i32).read_unaligned(),
        );
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).pitch), 0);
        if free_move != 0 && (base.offset(0x2868c_isize) as *mut i32).read_unaligned() == 0 {
            let mut dt: i32 =
                ((base.offset(0x2a6f4_isize) as *mut *mut i32).read_unaligned()).read_unaligned();
            dt = dt.clamp(0, 1024);
            {
                let address = core::ptr::addr_of_mut!((*s).yaw);
                core::ptr::write_unaligned(
                    address,
                    (address).read_unaligned()
                        + (key(base, 0x27de8) - key(base, 0x27d2c)) * dt * 90 / 16,
                );
            };
            {
                let address = core::ptr::addr_of_mut!((*s).yaw);
                core::ptr::write_unaligned(address, (address).read_unaligned() % (360 * 1024));
            };
            if ((s).read_unaligned()).yaw < 0 {
                {
                    let address = core::ptr::addr_of_mut!((*s).yaw);
                    core::ptr::write_unaligned(address, (address).read_unaligned() + 360 * 1024);
                };
            }
        }
    }
    if (base.offset(0x2868c_isize) as *mut i32).read_unaligned() == 0
        && (free_move != 0 || mouse_look != 0)
    {
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(*((ent as *mut i8).offset(28_isize) as *mut i32)),
            ((s).read_unaligned()).yaw,
        );
    }
    if free_move == 0 {
        if mouse_look != 0 && (base.offset(0x2868c_isize) as *mut i32).read_unaligned() == 0 {
            core::ptr::write_unaligned(
                core::ptr::addr_of_mut!(*((ent as *mut i8).offset(28_isize) as *mut i32)),
                (((s).read_unaligned()).yaw + 45 * 1024) / (90 * 1024) % 4 * 90 * 1024,
            );
        }
        if mouse_look != 0 {
            core::ptr::write_unaligned(
                core::ptr::addr_of_mut!(*((cam as *mut i8).offset(52_isize) as *mut i32)),
                ((s).read_unaligned()).yaw,
            );
            core::ptr::write_unaligned(
                core::ptr::addr_of_mut!(*((cam as *mut i8).offset(56_isize) as *mut i32)),
                ((s).read_unaligned()).pitch,
            );
            core::ptr::write_unaligned(
                core::ptr::addr_of_mut!(*((cam as *mut i8).offset(60_isize) as *mut i32)),
                0,
            );
        }
        return;
    }
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*((ent as *mut i8).offset(104_isize) as *mut i32)),
        -(1024),
    );
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*((ent as *mut i8).offset(108_isize) as *mut i32)),
        -(1024),
    );
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*((ent as *mut i8).offset(112_isize) as *mut i32)),
        1024,
    );
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*((ent as *mut i8).offset(116_isize) as *mut i32)),
        1024,
    );
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*((ent as *mut i8).offset(120_isize) as *mut i32)),
        1024,
    );
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*((ent as *mut i8).offset(124_isize) as *mut i32)),
        7168,
    );
    if fly_press != 0 && (base.offset(0x2868c_isize) as *mut i32).read_unaligned() == 0 {
        toggle_flight(base, ent);
    }
    let mut forward: i32 = key(base, S_key_w) - key(base, S_key_s);
    let mut strafe: i32 = key(base, S_key_a) - key(base, S_key_d);
    core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).forward), forward);
    core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).strafe), strafe);
    core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).moved), 0);
    core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).collision), 0);
    if ((flight).read_unaligned()).flying != 0
        && (base.offset(0x2868c_isize) as *mut i32).read_unaligned() == 0
    {
        let mut dt_0: i32 =
            ((base.offset(0x2a6f4_isize) as *mut *mut i32).read_unaligned()).read_unaligned();
        dt_0 = dt_0.clamp(0, 1024);
        let mut speed: i32 = dt_0 * speed_setting / 1024;
        let mut up: i32 = key(base, S_key_pgup) - key(base, S_key_pgdn);
        let mut count: i32 = (forward != 0) as i32 + (strafe != 0) as i32 + (up != 0) as i32;
        if count == 2 {
            speed = speed * 724 / 1024;
        } else if count == 3 {
            speed = speed * 591 / 1024;
        }
        let mut move_0: Vec_0 = Vec_0 {
            x: forward as var * speed as var,
            y: strafe as var * speed as var,
            z: 0 as var,
        };
        let mut angle: Vec_0 = Vec_0 {
            x: ((s).read_unaligned()).yaw as var,
            y: ((s).read_unaligned()).pitch as var,
            z: 0 as var,
        };
        ::core::mem::transmute::<
            isize,
            Option<unsafe extern "C" fn(*mut Vec_0, *mut Vec_0) -> ()>,
        >((base.offset(0x2aea8_isize) as *mut i32).read_unaligned() as isize)
            .unwrap_unchecked()(&raw mut move_0, &raw mut angle);
        {
            let address = core::ptr::addr_of_mut!(*((ent as *mut i8).offset(16_isize) as *mut i32));
            core::ptr::write_unaligned(address, (address).read_unaligned() + move_0.x);
        };
        {
            let address = core::ptr::addr_of_mut!(*((ent as *mut i8).offset(20_isize) as *mut i32));
            core::ptr::write_unaligned(address, (address).read_unaligned() + move_0.y);
        };
        {
            let address = core::ptr::addr_of_mut!(*((ent as *mut i8).offset(24_isize) as *mut i32));
            core::ptr::write_unaligned(address, (address).read_unaligned() + move_0.z + up * speed);
        };
        if count != 0 {
            core::ptr::write_unaligned(
                core::ptr::addr_of_mut!(*(frame.offset(0x18_isize) as *mut i32)),
                1024,
            );
            core::ptr::write_unaligned(
                core::ptr::addr_of_mut!(*(base.offset(0x267f4_isize) as *mut i32)),
                1024,
            );
        }
    } else if (forward != 0 || strafe != 0)
        && (base.offset(0x2868c_isize) as *mut i32).read_unaligned() == 0
        && ((base.offset(0x2869c_isize) as *mut i32).read_unaligned() >= 5 * 1024
            || ((profile).read_unaligned()).god_mode != 0
                && ((profile).read_unaligned()).completed != 0)
    {
        recover_corner(base, ent);
        let mut dt_1: i32 =
            ((base.offset(0x2a6f4_isize) as *mut *mut i32).read_unaligned()).read_unaligned();
        dt_1 = dt_1.clamp(0, 1024);
        let mut speed_0: i32 = dt_1 * speed_setting / 1024;
        if forward != 0 && strafe != 0 {
            speed_0 = speed_0 * 724 / 1024;
        }
        let mut rel: Vec_0 = Vec_0 {
            x: forward as var * speed_0 as var,
            y: strafe as var * speed_0 as var,
            z: 0 as var,
        };
        let mut intended: Vec_0 = rel;
        let mut angle_0: Vec_0 = Vec_0 {
            x: ((s).read_unaligned()).yaw as var,
            y: 0 as var,
            z: 0 as var,
        };
        ::core::mem::transmute::<
            isize,
            Option<unsafe extern "C" fn(*mut Vec_0, *mut Vec_0) -> ()>,
        >((base.offset(0x2aea8_isize) as *mut i32).read_unaligned() as isize)
            .unwrap_unchecked()(&raw mut intended, &raw mut angle_0);
        let mut before_x: i32 = ((ent as *mut i8).offset(16_isize) as *mut i32).read_unaligned();
        let mut before_y: i32 = ((ent as *mut i8).offset(20_isize) as *mut i32).read_unaligned();
        let mut facing: i32 = ((ent as *mut i8).offset(28_isize) as *mut i32).read_unaligned();
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(*((ent as *mut i8).offset(28_isize) as *mut i32)),
            0,
        );
        let mut axis: Vec_0 = Vec_0 {
            x: intended.x,
            y: 0 as var,
            z: 0 as var,
        };
        walk_axis(base, ent, axis, &raw mut (*s).collision);
        axis.x = 0 as var;
        axis.y = intended.y;
        walk_axis(base, ent, axis, &raw mut (*s).collision);
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(*((ent as *mut i8).offset(28_isize) as *mut i32)),
            facing,
        );
        let mut actual: Vec_0 = Vec_0 {
            x: ((ent as *mut i8).offset(16_isize) as *mut i32).read_unaligned() - before_x as var,
            y: ((ent as *mut i8).offset(20_isize) as *mut i32).read_unaligned() - before_y as var,
            z: 0 as var,
        };
        let mut distance: i32 =
            ::core::mem::transmute::<isize, Option<unsafe extern "C" fn(*mut Vec_0) -> i32>>(
                (base.offset(0x2ae98_isize) as *mut i32).read_unaligned() as isize,
            )
            .unwrap_unchecked()(&raw mut actual);
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).moved), distance);
        if distance > 0 {
            {
                let address = core::ptr::addr_of_mut!((*s).distance);
                core::ptr::write_unaligned(address, (address).read_unaligned() + distance);
            };
            if ((s).read_unaligned()).distance >= 16384 {
                {
                    let address = core::ptr::addr_of_mut!((*s).distance);
                    core::ptr::write_unaligned(address, (address).read_unaligned() - 16384);
                };
                ::core::mem::transmute::<isize, Option<unsafe extern "C" fn(i32) -> ()>>(
                    (base.offset(0x6d8_isize) as *mut i32).read_unaligned() as isize,
                )
                .unwrap_unchecked()(
                    (base.offset(0x280ec_isize) as *mut i32).read_unaligned()
                );
                ::core::mem::transmute::<
                    isize,
                    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
                >((base.offset(0x1c4_isize) as *mut i32).read_unaligned() as isize)
                .unwrap_unchecked()(ent as *mut ::core::ffi::c_void);
            }
            core::ptr::write_unaligned(
                core::ptr::addr_of_mut!(*(frame.offset(0x18_isize) as *mut i32)),
                1024,
            );
            core::ptr::write_unaligned(
                core::ptr::addr_of_mut!(*(base.offset(0x267f4_isize) as *mut i32)),
                1024,
            );
            core::ptr::write_unaligned(
                core::ptr::addr_of_mut!(*(base.offset(0x28f58_isize) as *mut i32)),
                1024,
            );
            core::ptr::write_unaligned(
                core::ptr::addr_of_mut!(*(base.offset(0x268d4_isize) as *mut i32)),
                0,
            );
            core::ptr::write_unaligned(
                core::ptr::addr_of_mut!(*(base.offset(0x26884_isize) as *mut i32)),
                0,
            );
            core::ptr::write_unaligned(
                core::ptr::addr_of_mut!(*(base.offset(0x26880_isize) as *mut i32)),
                0,
            );
            core::ptr::write_unaligned(
                core::ptr::addr_of_mut!(*(base.offset(0x2826c_isize) as *mut i32)),
                0,
            );
            let mut p_0: *mut i32 = (base.offset(0x26a74_isize) as *mut *mut i32).read_unaligned();
            if !p_0.is_null() {
                {
                    let address =
                        core::ptr::addr_of_mut!(*((p_0 as *mut i8).offset(28_isize) as *mut i32));
                    core::ptr::write_unaligned(address, (address).read_unaligned() & !(16384));
                };
            }
            p_0 = (base.offset(0x26a78_isize) as *mut *mut i32).read_unaligned();
            if !p_0.is_null() {
                {
                    let address =
                        core::ptr::addr_of_mut!(*((p_0 as *mut i8).offset(28_isize) as *mut i32));
                    core::ptr::write_unaligned(address, (address).read_unaligned() & !(16384));
                };
            }
        }
    }
    let mut use_0: i32 = (key(base, S_key_r) != 0
        || key(base, S_mouse_left) != 0
        || (base.offset(0x2adb4_isize) as *mut i32).read_unaligned() != 0)
        as i32;
    let mut press: i32 = (use_0 != 0 && ((s).read_unaligned()).use_down == 0) as i32;
    core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).use_down), use_0);
    if ((s).read_unaligned()).bump_timer > 0 {
        {
            let address = core::ptr::addr_of_mut!((*s).bump_timer);
            core::ptr::write_unaligned(
                address,
                (address).read_unaligned()
                    - ((base.offset(0x2a6f4_isize) as *mut *mut i32).read_unaligned())
                        .read_unaligned(),
            );
        };
    }
    let mut bump: i32 = (forward > 0
        && ((base.offset(0x2869c_isize) as *mut i32).read_unaligned() >= 5 * 1024
            || ((profile).read_unaligned()).god_mode != 0
                && ((profile).read_unaligned()).completed != 0)
        && (base.offset(0x268d4_isize) as *mut i32).read_unaligned() == 0
        // Movement clears stale context. Refresh it immediately while approaching,
        // even when sliding or still moving; throttle only stationary bumps.
        && (((s).read_unaligned()).moved != 0 || ((s).read_unaligned()).bump_timer <= 0))
        as i32;
    if ((flight).read_unaligned()).flying == 0
        && (base.offset(0x2868c_isize) as *mut i32).read_unaligned() == 0
        && (press != 0 || bump != 0)
    {
        interact_only(base, s, ent, frame);
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).bump_timer), 5 * 1024);
    }
    if (base.offset(0x2868c_isize) as *mut i32).read_unaligned() == 0 {
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(*((cam as *mut i8).offset(40_isize) as *mut i32)),
            ((ent as *mut i8).offset(16_isize) as *mut i32).read_unaligned(),
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(*((cam as *mut i8).offset(44_isize) as *mut i32)),
            ((ent as *mut i8).offset(20_isize) as *mut i32).read_unaligned(),
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(*((cam as *mut i8).offset(48_isize) as *mut i32)),
            ((ent as *mut i8).offset(24_isize) as *mut i32).read_unaligned() + 8192,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(*(frame.offset(0x20_isize) as *mut i32)),
            ((ent as *mut i8).offset(16_isize) as *mut i32).read_unaligned(),
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(*(frame.offset(0x24_isize) as *mut i32)),
            ((ent as *mut i8).offset(20_isize) as *mut i32).read_unaligned(),
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(*(frame.offset(0x28_isize) as *mut i32)),
            ((ent as *mut i8).offset(24_isize) as *mut i32).read_unaligned() + 8192,
        );
    }
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*((cam as *mut i8).offset(52_isize) as *mut i32)),
        ((s).read_unaligned()).yaw,
    );
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*((cam as *mut i8).offset(56_isize) as *mut i32)),
        ((s).read_unaligned()).pitch,
    );
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*((cam as *mut i8).offset(60_isize) as *mut i32)),
        0,
    );
}
#[no_mangle]
/// # Safety
/// Call only on the game thread. `base` must address the supported, initialized
/// script image, with valid engine objects and function imports at its known offsets.
/// No Rust references may alias engine memory modified by this call or its callbacks.
pub unsafe extern "C" fn rebind(mut base: *mut i8, mut original: i32, mut kind: i32) -> i32 {
    if kind == 6 {
        ui_mouse(base);
    }
    if isles_menu_visible() != 0 {
        return 0;
    }
    if key(base, S_window_focus) == 0 {
        return original;
    }
    let mut ui: *mut State = base.offset(0x196600_isize).offset(-0x45_isize) as *mut State;
    if kind == 6 {
        return if original != 0 || ((ui).read_unaligned()).click != 0 {
            1024
        } else {
            0
        };
    }
    if kind == 7 {
        return if original != 0 || ((ui).read_unaligned()).back != 0 {
            1024
        } else {
            0
        };
    }
    if (2..=5).contains(&kind) {
        let offset = [S_key_cuu, S_key_cud, S_key_cul, S_key_cur][(kind - 2) as usize];
        return if original != 0 || key(base, offset) != 0 {
            1024
        } else {
            0
        };
    }
    let mut s: *mut State = base.offset(0x196600_isize).offset(-0x45_isize) as *mut State;
    let mut captured: i32 = (((s).read_unaligned()).magic == 0x43414c4d
        && ((s).read_unaligned()).enabled != 0
        && ((s).read_unaligned()).active != 0
        && (base.offset(0x27eac_isize) as *mut i32).read_unaligned() == 0
        && (base.offset(0x28680_isize) as *mut i32).read_unaligned() > 0
        && menu_context(base) == 0) as i32;
    let mut pressed: i32 = original;
    if kind == 0 {
        // Reserve R for interaction, even if native Activate was rebound to R.
        pressed = if key(base, S_key_r) != 0 {
            0
        } else {
            original | (captured != 0 && key(base, S_mouse_left) != 0) as i32
        };
    }
    if kind == 1 {
        pressed |=
            (key(base, S_key_space) != 0 || captured != 0 && key(base, S_mouse_right) != 0) as i32;
    }
    if pressed != 0 {
        1024
    } else {
        0
    }
}
#[no_mangle]
/// # Safety
/// Call only on the game thread. `base` must address the supported, initialized
/// script image, with valid engine objects and function imports at its known offsets.
/// No Rust references may alias engine memory modified by this call or its callbacks.
/// `from` and `to` must point to valid, initialized, writable engine vectors.
pub unsafe extern "C" fn interaction_trace(
    mut base: *mut i8,
    mut from: *mut Vec_0,
    mut to: *mut Vec_0,
    mut flags: i32,
    mut yaw: i32,
) -> i32 {
    let mut direction: Vec_0 = Vec_0 {
        x: 18 as var * 1024 as var,
        y: 0 as var,
        z: 0 as var,
    };
    let mut angle: Vec_0 = Vec_0 {
        x: yaw as var,
        y: 0 as var,
        z: 0 as var,
    };
    ::core::mem::transmute::<isize, Option<unsafe extern "C" fn(*mut Vec_0, *mut Vec_0) -> ()>>(
        (base.offset(0x2aea8_isize) as *mut i32).read_unaligned() as isize,
    )
    .unwrap_unchecked()(&raw mut direction, &raw mut angle);
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!((*to).x),
        ((from).read_unaligned()).x + direction.x,
    );
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!((*to).y),
        ((from).read_unaligned()).y + direction.y,
    );
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!((*to).z),
        ((from).read_unaligned()).z,
    );
    let mut distance: i32 =
        ::core::mem::transmute::<
            isize,
            Option<unsafe extern "C" fn(*mut Vec_0, *mut Vec_0, i32) -> i32>,
        >((base.offset(0x267b4_isize) as *mut i32).read_unaligned() as isize)
        .unwrap_unchecked()(from, to, flags);
    let mut hit: *mut i8 = ((base.offset(0x27368_isize) as *mut *mut i32).read_unaligned()
        as *mut *mut i8)
        .read_unaligned();
    let mut door: *mut i8 = if !hit.is_null() {
        (hit.offset(84_isize) as *mut *mut i8).read_unaligned()
    } else {
        ::core::ptr::null_mut::<i8>()
    };
    if !door.is_null() && (door.offset(148_isize) as *mut i32).read_unaligned() == 2048 {
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(
                (*(base.offset(0x196600_isize).offset(-0x45_isize) as *mut State)).door_target
            ),
            door as i32,
        );
    }
    distance
}
#[cfg_attr(isles_test, no_mangle)]
unsafe extern "C" fn dialogue_target(mut entity: *mut i8) -> i32 {
    if entity.is_null() {
        return 0;
    }
    let mut type_0: i32 = (entity.offset(148_isize) as *mut i32).read_unaligned() / 1024;
    (type_0 == 6
        || type_0 == 7
        || type_0 == 9
        || type_0 == 21
        || type_0 == 24
        || type_0 == 41
        || type_0 == 42
        || type_0 == 66
        || type_0 == 70
        || type_0 == 77
        || type_0 == 79
        || type_0 == 84
        || type_0 == 85
        || type_0 == 86) as i32
}
#[no_mangle]
/// # Safety
/// Call only on the game thread. `base` must address the supported, initialized
/// script image, with valid engine objects and function imports at its known offsets.
/// No Rust references may alias engine memory modified by this call or its callbacks.
/// `from` and `to` must point to valid, initialized, writable engine vectors.
pub unsafe extern "C" fn use_trace(
    mut base: *mut i8,
    mut from: *mut Vec_0,
    mut to: *mut Vec_0,
    mut flags: i32,
    mut yaw: i32,
) -> i32 {
    let mut distance: i32 = interaction_trace(base, from, to, flags, yaw);
    let mut hit: *mut i8 = ((base.offset(0x27368_isize) as *mut *mut i32).read_unaligned()
        as *mut *mut i8)
        .read_unaligned();
    let mut entity: *mut i8 = if !hit.is_null() {
        (hit.offset(84_isize) as *mut *mut i8).read_unaligned()
    } else {
        ::core::ptr::null_mut::<i8>()
    };
    if dialogue_target(entity) != 0 {
        return distance;
    }
    let mut type_0: i32 = if !entity.is_null() {
        (entity.offset(148_isize) as *mut i32).read_unaligned() / 1024
    } else {
        0
    };
    if !entity.is_null() && type_0 != 0 && type_0 != 1 && type_0 != 3 && type_0 != 5 && type_0 != 33
    {
        return distance;
    }
    let mut step: i32 = 1;
    while step <= 6 {
        let mut offset: i32 = (step + 1) / 2 * 5 * 1024;
        if step & 1 != 0 {
            offset = -offset;
        }
        distance = interaction_trace(base, from, to, flags, yaw + offset);
        hit = ((base.offset(0x27368_isize) as *mut *mut i32).read_unaligned() as *mut *mut i8)
            .read_unaligned();
        entity = if !hit.is_null() {
            (hit.offset(84_isize) as *mut *mut i8).read_unaligned()
        } else {
            ::core::ptr::null_mut::<i8>()
        };
        if dialogue_target(entity) != 0 {
            return distance;
        }
        step += 1;
    }
    interaction_trace(base, from, to, flags, yaw)
}
