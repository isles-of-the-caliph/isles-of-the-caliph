//! Game-thread frame loop, UI callbacks and per-save lifecycle.
//! Read the sidecar before native loading can autosave; retain that profile until load completion.
#[cfg(feature = "debug-tools")]
static mut travel_pending: i32 = 0;
use crate::repeat::isles_repeat_poll;
use crate::shortcuts::isles_shortcuts;
use crate::types::*;
// Engine memory and patched instructions can be unaligned.
// All raw loads/stores preserve x86 unaligned access semantics.
extern "C" {
    fn isles_defaults(p: *mut IslesProfile, id_lo: IslesU32, id_hi: IslesU32);
    fn isles_active(a: IslesActivity) -> i32;
    fn isles_tick(p: *mut IslesProfile, elapsed_ms: IslesU32, a: IslesActivity);
    fn isles_set_god(p: *mut IslesProfile, enabled: i32) -> i32;
    fn isles_complete(p: *mut IslesProfile);
    fn isles_defeat(p: *mut IslesProfile, enemy_type: i32, player_credit: i32);
    fn isles_can_spawn(p: *const IslesProfile, enemy_type: i32) -> i32;
    fn isles_penalized(p: *const IslesProfile) -> i32;
    fn isles_menu_open(m: *mut IslesMenu, p: *const IslesProfile);
    fn isles_menu_activate(
        m: *mut IslesMenu,
        p: *mut IslesProfile,
        r: *mut IslesResources,
        direction: i32,
    ) -> IslesRequest;
    fn isles_menu_row_x(m: *const IslesMenu, row: i32) -> i32;
    fn isles_menu_row_y(m: *const IslesMenu, row: i32) -> i32;
    fn isles_menu_hit(m: *const IslesMenu, x: i32, y: i32) -> i32;
    fn isles_menu_move(m: *mut IslesMenu, direction: i32);
    fn isles_menu_slider(m: *mut IslesMenu, p: *mut IslesProfile, x: i32) -> i32;
    fn isles_menu_render(m: *const IslesMenu, p: *const IslesProfile, painter: IslesPainter);
    fn isles_hud_render(p: *const IslesProfile, painter: IslesPainter);
    fn isles_profile_load(base: *mut i8, slot_0: i32, profile_0: *mut IslesProfile) -> i32;
    fn isles_profile_save(
        base: *mut i8,
        slot_0: i32,
        profile_0: *mut IslesProfile,
        rebind: i32,
    ) -> i32;
    fn isles_cleanse_native(p: *mut IslesProfile, base: *mut i8) -> i32;
    fn isles_boost_native(
        p: *mut IslesProfile,
        value: *mut i32,
        maximum: i32,
        kind: IslesBoost,
        alive: i32,
    ) -> i32;
    fn isles_clock_minutes(height: i32, direction: i32) -> i32;
    fn isles_clock_phase_minutes(minutes: i32, height: *mut i32, direction: *mut i32) -> i32;
    fn isles_options_labels(base: *mut i8);
    fn isles_options_apply(base: *mut i8);
    fn isles_options_audio(base: *mut i8);
    fn isles_enemy_index(category: i32, species: i32) -> i32;
    fn isles_spawn_native(base: *mut i8, index: i32) -> i32;
    fn isles_spawn_message() -> *const i8;
    fn controller(base: *mut i8, frame: *mut i8);
}

pub const ISLES_MINIMAP_BELOW: IslesFeature = 64;
pub const ISLES_LIGHTING: IslesFeature = 32;
pub const ISLES_FLIGHT: IslesFeature = 16;
pub const ISLES_CURSOR_CAPTURE: IslesFeature = 8;
pub const ISLES_MENU_MOUSE: IslesFeature = 4;
pub const ISLES_MOUSE_LOOK: IslesFeature = 2;
pub const ISLES_FREE_MOVEMENT: IslesFeature = 1;

pub const ISLES_SILVER: IslesBoost = 2;
pub const ISLES_STAMINA: IslesBoost = 1;
pub const ISLES_HP: IslesBoost = 0;

pub const ISLES_FOOTER_Y: u32 = 225;
pub const ISLES_ROW_END: u32 = 227;
pub const ISLES_ROW_STEP: u32 = 18;
pub const ISLES_ROW_Y: u32 = 89;
pub const ISLES_MENU_H: u32 = 220;
pub const ISLES_MENU_W: u32 = 552;
pub const ISLES_MENU_Y: u32 = 44;
pub const ISLES_MENU_X: u32 = 44;

pub const ISLES_CLEANSE: IslesCommand = 5;
pub const ISLES_CLOSE: IslesCommand = 4;
pub const ISLES_SAVE_SETTINGS: IslesCommand = 3;
pub const ISLES_SPAWN: IslesCommand = 2;
pub const ISLES_SET_TIME: IslesCommand = 1;
pub const ISLES_NONE: IslesCommand = 0;

pub const ISLES_ENEMIES: IslesPage = 3;
pub const ISLES_ASSISTANCE: IslesPage = 2;
pub const ISLES_WORLD: IslesPage = 1;
pub const ISLES_CONTROLS: IslesPage = 0;

pub type U = u32;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NativeVec {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}
pub const S_quest_pan: i32 = 0x28efc;
pub const S_config_pan: i32 = 0x26878;
pub const S_player_health: i32 = 0x28680;
pub const S_window_focus: i32 = 0x2afb0;
pub const S_key_esc: i32 = 0x27d40;
pub const S_dialogue_pan: i32 = 0x26a74;
pub const S_player_stamina: i32 = 0x2869c;
pub const S_mouse_left: i32 = 0x2809c;
pub const S_key_cuu: i32 = 0x27d18;
pub const S_key_cud: i32 = 0x27d0c;
pub const S_key_cul: i32 = 0x27d10;
pub const S_key_cur: i32 = 0x27d14;
pub const S_intro_pan: i32 = 0x273f4;
pub const ISLES_SHORTCUT_COUNT: i32 = 55;

#[cfg_attr(isles_test, no_mangle)]
static mut profile: IslesProfile = IslesProfile {
    schema: 0,
    profile_id_lo: 0,
    profile_id_hi: 0,
    settings: IslesSettings {
        features: 0,
        sensitivity_milli: 0,
        speed_milli: 0,
        invert_y: 0,
        pitch_limit: 0,
        flight_key: 0,
        lighting_key: 0,
    },
    defeated: [0; 4],
    completed: 0,
    god_mode: 0,
    penalty_ms: 0,
};
#[cfg_attr(isles_test, no_mangle)]
static mut menu: IslesMenu = IslesMenu {
    open: 0,
    page: 0,
    row: 0,
    enemy_type: 0,
    clock_hour: 0,
    previous_buttons: 0,
    binding: 0,
    clock_base_hour: 0,
    clock_minute: 0,
    clock_adjusted: 0,
    movement_enabled: 0,
};
#[cfg_attr(isles_test, no_mangle)]
static mut initialized: i32 = 0;
static mut previous: i32 = 0;
static mut guard: i32 = 0;
static mut persist_error: i32 = 0;
static mut prior_menu: i32 = 0;
#[cfg_attr(isles_test, no_mangle)]
static mut slot: i32 = 0;
static mut was_active: i32 = 0;
static mut dirty: i32 = 0;
static mut last_tick: U = 0;
static mut last_persist: U = 0;
static mut boost_repeat: IslesRepeat = IslesRepeat {
    last: 0,
    interval: 0,
    active: 0,
    target: 0,
};
#[cfg_attr(isles_test, no_mangle)]
static mut loading_profile: i32 = 0;
static mut notice: *const i8 = ::core::ptr::null::<i8>();
static mut my: i32 = 0;
static mut mouse_initialized: i32 = 0;
static mut slider_drag: i32 = 0;
static mut mx: i32 = 0;
static mut shortcut_held: [u8; 55] = [0; 55];
#[inline(never)]
unsafe extern "C" fn down(mut base: *mut i8, mut offset: i32) -> i32 {
    let mut p: *mut i32 = (base.offset(offset as isize) as *mut *mut i32).read_unaligned();
    (!p.is_null() && (p).read_unaligned() != 0) as i32
}
unsafe extern "C" fn panel_shown(mut base: *mut i8, mut offset: i32) -> i32 {
    let mut p: *mut i8 =
        (base.offset(offset as isize) as *mut *mut i32).read_unaligned() as *mut i8;
    (!p.is_null() && (p.offset(28_isize) as *mut i32).read_unaligned() & 16384 != 0) as i32
}
#[no_mangle]
/// # Safety
/// Call only on the game thread. Access through the returned pointer must not
/// overlap other profile accesses or survive a callback that mutates the profile.
pub unsafe extern "C" fn isles_profile() -> *mut IslesProfile {
    &raw mut profile
}
#[no_mangle]
/// # Safety
/// Call only on the game thread, with no concurrent access to runtime globals.
pub unsafe extern "C" fn isles_menu_visible() -> i32 {
    (menu.open != 0 || guard != 0) as i32
}
#[no_mangle]
/// # Safety
/// Call only on the game thread, with no concurrent access to runtime globals.
pub unsafe extern "C" fn isles_feature(mut f: u32) -> i32 {
    (profile.settings.features & f != 0) as i32
}
#[no_mangle]
/// # Safety
/// Call only on the game thread, with no concurrent access to runtime globals.
pub unsafe extern "C" fn isles_runtime_ready() -> i32 {
    initialized
}
static mut ui_menu: *mut ::core::ffi::c_void =
    ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void;
static mut ui_frame: *mut ::core::ffi::c_void =
    ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void;
static mut ui_button: *mut ::core::ffi::c_void =
    ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void;
static mut ui_menu_width: i32 = 0;
static mut ui_menu_height: i32 = 0;
static mut ui_menu_attempted: i32 = 0;
static mut ui_font_height: i32 = 0;
unsafe extern "C" fn texture(
    mut base: *mut i8,
    mut map: *mut ::core::ffi::c_void,
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut sx: i32,
    mut sy: i32,
    mut sw: i32,
    mut sh: i32,
) {
    if map.is_null() {
        return;
    }
    let mut screen: *mut i32 = (base.offset(0x29034_isize) as *mut *mut i32).read_unaligned();
    let mut pos: NativeVec = NativeVec {
        x: x * (screen.offset(0_isize)).read_unaligned() / 640,
        y: y * (screen.offset(1_isize)).read_unaligned() / 360,
        z: 0,
    };
    let mut origin: NativeVec = NativeVec {
        x: sx * 1024,
        y: sy * 1024,
        z: 0,
    };
    let mut size: NativeVec = NativeVec {
        x: sw * 1024,
        y: sh * 1024,
        z: 0,
    };
    let mut scale: NativeVec = NativeVec {
        x: w * (screen.offset(0_isize)).read_unaligned() / (640 * sw),
        y: h * (screen.offset(1_isize)).read_unaligned() / (360 * sh),
        z: 0,
    };
    let mut color: NativeVec = NativeVec {
        x: 255 * 1024,
        y: 255 * 1024,
        z: 255 * 1024,
    };
    ::core::mem::transmute::<
        isize,
        Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *mut NativeVec,
                *mut NativeVec,
                *mut NativeVec,
                *mut NativeVec,
                *mut NativeVec,
                i32,
                i32,
            ) -> (),
        >,
    >((base.offset(0x26b2c_isize) as *mut i32).read_unaligned() as isize)
    .unwrap_unchecked()(
        map,
        &raw mut pos,
        &raw mut origin,
        &raw mut size,
        &raw mut scale,
        &raw mut color,
        100 * 1024,
        0,
    );
}
pub(crate) unsafe extern "C" fn solid(
    mut base: *mut i8,
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut blue: i32,
    mut green: i32,
    mut red: i32,
) {
    let mut size: *mut i32 = (base.offset(0x29034_isize) as *mut *mut i32).read_unaligned();
    let mut pos: NativeVec = NativeVec {
        x: x * (size.offset(0_isize)).read_unaligned() / 640,
        y: y * (size.offset(1_isize)).read_unaligned() / 360,
        z: 0,
    };
    let mut extent: NativeVec = NativeVec {
        x: w * (size.offset(0_isize)).read_unaligned() / 640,
        y: h * (size.offset(1_isize)).read_unaligned() / 360,
        z: 0,
    };
    let mut color: NativeVec = NativeVec {
        x: blue * 1024,
        y: green * 1024,
        z: red * 1024,
    };
    ::core::mem::transmute::<
        isize,
        Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *mut NativeVec,
                *mut ::core::ffi::c_void,
                *mut NativeVec,
                *mut ::core::ffi::c_void,
                *mut NativeVec,
                i32,
                i32,
            ) -> (),
        >,
    >((base.offset(0x26b2c_isize) as *mut i32).read_unaligned() as isize)
    .unwrap_unchecked()(
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
        &raw mut pos,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
        &raw mut extent,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
        &raw mut color,
        100 * 1024,
        0,
    );
}
unsafe extern "C" fn paint_text(
    mut ctx: *mut ::core::ffi::c_void,
    mut x: i32,
    mut y: i32,
    mut text: *const i8,
    mut selected: i32,
    mut disabled: i32,
) {
    let mut base: *mut i8 = ctx as *mut i8;
    let mut size: *mut i32 = (base.offset(0x29034_isize) as *mut *mut i32).read_unaligned();
    let mut font_height: i32 = 15 * (size.offset(1_isize)).read_unaligned() / 360;
    if (base.offset(0x26b34_isize) as *mut i32).read_unaligned() != 0
        && font_height != ui_font_height
    {
        ::core::mem::transmute::<
            isize,
            Option<unsafe extern "C" fn(*const i8, i32, i32, i32) -> ()>,
        >((base.offset(0x26b34_isize) as *mut i32).read_unaligned() as isize)
            .unwrap_unchecked()(
            b"Arial\0" as *const u8 as *const i8,
            0,
            font_height,
            100 * 1024,
        );
        ui_font_height = font_height;
    }
    let mut selection_width: i32 = if menu.row == 10 {
        60
    } else if menu.row >= 8 {
        190
    } else if menu.page == ISLES_CONTROLS as i32 {
        232
    } else {
        470
    };
    if selected != 0 {
        if ui_button.is_null() && (base.offset(0x26694_isize) as *mut i32).read_unaligned() != 0 {
            ui_button =
                ::core::mem::transmute::<
                    isize,
                    Option<unsafe extern "C" fn(*const i8) -> *mut ::core::ffi::c_void>,
                >(
                    (base.offset(0x26694_isize) as *mut i32).read_unaligned() as isize
                )
                .unwrap_unchecked()(b"button_menu2.png\0" as *const u8 as *const i8);
        }
        if !ui_button.is_null() {
            texture(
                base,
                ui_button,
                x - 4,
                y - 1,
                selection_width,
                ISLES_ROW_STEP as i32,
                0,
                0,
                332,
                22,
            );
        } else {
            solid(
                base,
                x - 4,
                y - 1,
                selection_width,
                ISLES_ROW_STEP as i32,
                25,
                170,
                230,
            );
        }
    }
    let mut hud: i32 = (x == 580 && y == 253) as i32;
    if hud != 0 && menu.open != 0 {
        x -= 70;
        y += ISLES_MENU_Y as i32 - 120;
    }
    let mut parchment: i32 = (!ui_menu.is_null() && menu.open != 0 && hud == 0) as i32;
    let mut shade: i32 = if disabled != 0 {
        if parchment != 0 {
            100
        } else {
            140
        }
    } else if selected != 0 {
        25
    } else if parchment != 0 {
        35
    } else {
        230
    };
    let mut color: NativeVec = NativeVec {
        x: shade * 1024,
        y: shade * 1024,
        z: shade * 1024,
    };
    ::core::mem::transmute::<
        isize,
        Option<unsafe extern "C" fn(*const i8, i32, i32, *mut NativeVec) -> ()>,
    >((base.offset(0x26b30_isize) as *mut i32).read_unaligned() as isize)
    .unwrap_unchecked()(
        text,
        x * (size.offset(0_isize)).read_unaligned() / 640,
        y * (size.offset(1_isize)).read_unaligned() / 360,
        &raw mut color,
    );
}
/// Inventory labels use a compact font, restored through the normal painter cache.
pub(crate) unsafe fn inventory_text(base: *mut i8, x: i32, y: i32, text: *const i8) {
    let size = (base.add(0x29034) as *const *const i32).read_unaligned();
    let width = size.read_unaligned();
    let height = size.add(1).read_unaligned();
    let mode: unsafe extern "C" fn(*const i8, i32, i32, i32) =
        core::mem::transmute((base.add(0x26b34) as *const i32).read_unaligned());
    mode(c"Arial".as_ptr(), 0, 9 * height / 360, 100 * 1024);
    ui_font_height = 0;
    let mut color = NativeVec {
        x: 255 * 1024,
        y: 255 * 1024,
        z: 255 * 1024,
    };
    let draw: unsafe extern "C" fn(*const i8, i32, i32, *mut NativeVec) =
        core::mem::transmute((base.add(0x26b30) as *const i32).read_unaligned());
    draw(text, x * width / 640, y * height / 360, &raw mut color);
}
unsafe extern "C" fn paint_background(
    mut ctx: *mut ::core::ffi::c_void,
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
) {
    let mut base: *mut i8 = ctx as *mut i8;
    if w == ISLES_MENU_W as i32 && h == ISLES_MENU_H as i32 {
        if ui_menu_attempted == 0 && (base.offset(0x26694_isize) as *mut i32).read_unaligned() != 0
        {
            ui_menu_attempted = 1;
            ui_menu = ::core::mem::transmute::<
                isize,
                Option<unsafe extern "C" fn(*const i8) -> *mut ::core::ffi::c_void>,
            >(
                (base.offset(0x26694_isize) as *mut i32).read_unaligned() as isize
            )
            .unwrap_unchecked()(b"isles-menu.png\0" as *const u8 as *const i8);
            if !ui_menu.is_null()
                && (base.offset(0x26708_isize) as *mut i32).read_unaligned() != 0
                && (base.offset(0x266b8_isize) as *mut i32).read_unaligned() != 0
            {
                ui_menu_width = ::core::mem::transmute::<
                    isize,
                    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32>,
                >(
                    (base.offset(0x26708_isize) as *mut i32).read_unaligned() as isize,
                )
                .unwrap_unchecked()(ui_menu)
                    / 1024;
                ui_menu_height = ::core::mem::transmute::<
                    isize,
                    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> i32>,
                >(
                    (base.offset(0x266b8_isize) as *mut i32).read_unaligned() as isize,
                )
                .unwrap_unchecked()(ui_menu)
                    / 1024;
            }
            if ui_menu_width <= 0 || ui_menu_height <= 0 {
                ui_menu = ::core::ptr::null_mut::<::core::ffi::c_void>();
            }
        }
        if !ui_menu.is_null() {
            texture(
                base,
                ui_menu,
                x,
                y,
                w,
                h,
                0,
                0,
                ui_menu_width,
                ui_menu_height,
            );
            return;
        }
    }
    if w == 80 && h == 34 && menu.open != 0 {
        x -= 70;
        y += ISLES_MENU_Y as i32 - 120;
    }
    if ui_frame.is_null() && (base.offset(0x26694_isize) as *mut i32).read_unaligned() != 0 {
        ui_frame = ::core::mem::transmute::<
            isize,
            Option<unsafe extern "C" fn(*const i8) -> *mut ::core::ffi::c_void>,
        >((base.offset(0x26694_isize) as *mut i32).read_unaligned() as isize)
        .unwrap_unchecked()(b"dialogue.png\0" as *const u8 as *const i8);
    }
    if ui_frame.is_null() {
        solid(base, x, y, w, h, 35, 90, 130);
        solid(base, x + 3, y + 3, w - 6, h - 6, 15, 25, 35);
    } else {
        let mut dx: [i32; 4] = [x, x + 9, x + w - 9, x + w];
        let mut dy: [i32; 4] = [y, y + 9, y + h - 9, y + h];
        let mut sx: [i32; 4] = [0, 9, 199, 208];
        let mut sy: [i32; 4] = [0, 9, 127, 136];
        let mut j: i32 = 0;
        while j < 3 {
            let mut i: i32 = 0;
            while i < 3 {
                texture(
                    base,
                    ui_frame,
                    dx[i as usize],
                    dy[j as usize],
                    dx[(i + 1) as usize] - dx[i as usize],
                    dy[(j + 1) as usize] - dy[j as usize],
                    sx[i as usize],
                    sy[j as usize],
                    sx[(i + 1) as usize] - sx[i as usize],
                    sy[(j + 1) as usize] - sy[j as usize],
                );
                i += 1;
            }
            j += 1;
        }
    }
    if w == 80 && h == 34 {
        solid(base, x + 9, y + 9, w - 18, h - 18, 0, 0, 0);
    }
}
unsafe extern "C" fn slider_box(
    mut base: *mut i8,
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut bright: i32,
) {
    let mut size: *mut i32 = (base.offset(0x29034_isize) as *mut *mut i32).read_unaligned();
    let mut pos: NativeVec = NativeVec {
        x: x * (size.offset(0_isize)).read_unaligned() / 640,
        y: y * (size.offset(1_isize)).read_unaligned() / 360,
        z: 0,
    };
    let mut extent: NativeVec = NativeVec {
        x: w * (size.offset(0_isize)).read_unaligned() / 640,
        y: h * (size.offset(1_isize)).read_unaligned() / 360,
        z: 0,
    };
    let mut color: NativeVec = NativeVec {
        x: if bright != 0 { 50 * 1024 } else { 20 * 1024 },
        y: if bright != 0 { 180 * 1024 } else { 40 * 1024 },
        z: if bright != 0 { 230 * 1024 } else { 60 * 1024 },
    };
    ::core::mem::transmute::<
        isize,
        Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *mut NativeVec,
                *mut ::core::ffi::c_void,
                *mut NativeVec,
                *mut ::core::ffi::c_void,
                *mut NativeVec,
                i32,
                i32,
            ) -> (),
        >,
    >((base.offset(0x26b2c_isize) as *mut i32).read_unaligned() as isize)
    .unwrap_unchecked()(
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
        &raw mut pos,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
        &raw mut extent,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
        &raw mut color,
        100 * 1024,
        0,
    );
}
unsafe extern "C" fn paint_slider(
    mut ctx: *mut ::core::ffi::c_void,
    mut x: i32,
    mut y: i32,
    mut width: i32,
    mut value: i32,
    mut min: i32,
    mut max: i32,
    _selected: i32,
) {
    let mut base: *mut i8 = ctx as *mut i8;
    let mut at: i32 = (value - min) * (width - 6) / (max - min);
    slider_box(base, x, y + 5, width, 2, 0);
    slider_box(base, x, y + 5, at + 3, 2, 1);
    solid(base, x + at - 1, y, 8, 12, 0, 0, 0);
    slider_box(base, x + at, y + 1, 6, 10, 1);
}
unsafe extern "C" fn world_safe(mut base: *mut i8) -> i32 {
    ((base.offset(0x272e0_isize) as *mut i32).read_unaligned() != 0
        && (base.offset(0x28680_isize) as *mut i32).read_unaligned() > 0
        && (base.offset(0x27eac_isize) as *mut i32).read_unaligned() == 0
        && (base.offset(0x275c0_isize) as *mut i32).read_unaligned() == 0
        && (base.offset(0x27f4c_isize) as *mut i32).read_unaligned() == 0
        && panel_shown(base, S_dialogue_pan) == 0
        && panel_shown(base, S_quest_pan) == 0
        && panel_shown(base, S_intro_pan) == 0
        && panel_shown(base, S_config_pan) == 0
        && panel_shown(base, 0x2688c) == 0
        && panel_shown(base, 0x26890) == 0) as i32
}
unsafe extern "C" fn persist(mut base: *mut i8, mut rebind: i32) {
    if slot != 0 && dirty != 0 {
        persist_error = (isles_profile_save(base, slot, &raw mut profile, rebind) == 0) as i32;
        if persist_error == 0 {
            dirty = 0;
        }
    }
}
unsafe extern "C" fn close_menu(mut base: *mut i8) {
    menu.open = 0;
    menu.binding = 0;
    slider_drag = 0;
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*(base.offset(0x2803c_isize) as *mut i32)),
        prior_menu,
    );
    guard = 1;
    persist(base, 0);
}
unsafe extern "C" fn open_menu(mut base: *mut i8) {
    prior_menu = (base.offset(0x2803c_isize) as *mut i32).read_unaligned();
    isles_menu_open(&raw mut menu, &raw mut profile);
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*(base.offset(0x2803c_isize) as *mut i32)),
        10 * 1024,
    );
    guard = 1;
    mouse_initialized = 0;
    notice = ::core::ptr::null::<i8>();
}
#[no_mangle]
/// # Safety
/// Call only on the game thread. `base` must address the supported, initialized
/// script image, with valid engine objects and function imports at its known offsets.
/// No Rust references may alias engine memory modified by this call or its callbacks.
/// `frame` must be the writable saved-register frame for the corresponding
/// assembly hook; null is allowed only for entry paths that do not access it.
pub unsafe extern "C" fn isles_native_event(mut base: *mut i8, mut frame: *mut i8, mut event: i32) {
    if event == 10 {
        crate::levers::lever_use(base, (frame.add(0xd68) as *const *mut i8).read_unaligned());
        return;
    }
    if event == 1 || event == 2 || event == 6 {
        #[cfg(feature = "debug-tools")]
        {
            travel_pending = 0;
        }
        crate::levers::lever_reset();
    }
    if event == 8 {
        isles_options_apply(base);
        mouse_initialized = 0;
        slider_drag = 0;
        return;
    }
    if event == 9 {
        isles_options_labels(base);
        return;
    }
    if event == 7 {
        let mut enemy: *mut i8 =
            if !((base.offset(0x2825c_isize) as *mut *mut i32).read_unaligned()).is_null() {
                ((base.offset(0x2825c_isize) as *mut *mut i32).read_unaligned() as *mut *mut i8)
                    .read_unaligned()
            } else {
                ::core::ptr::null_mut::<i8>()
            };
        if initialized != 0
            && !enemy.is_null()
            && (enemy.offset(148_isize).offset((99 * 4) as isize) as *mut i32).read_unaligned() <= 0
        {
            let mut index: i32 = isles_enemy_index(
                (enemy.offset(148_isize) as *mut i32).read_unaligned() / 1024,
                (enemy.offset(152_isize) as *mut i32).read_unaligned() / 1024,
            );
            if index >= 0 && isles_can_spawn(&raw mut profile, index) == 0 {
                isles_defeat(&raw mut profile, index, 1);
                dirty = 1;
                persist(base, 0);
            }
        }
        return;
    }
    if event == 6 {
        let mut target: i32 = (frame as *mut i32).read_unaligned() / 1024;
        isles_defaults(&raw mut profile, 1 as IslesU32, 1 as IslesU32);
        slot = 0;
        if isles_profile_load(base, target, &raw mut profile) != 0 {
            slot = target;
        }
        initialized = 1;
        dirty = 0;
        persist_error = 0;
        loading_profile = 1;
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(*(base.offset((0x1966c0 - 0x45 + 44) as isize,) as *mut i32)),
            0,
        );
        menu.open = 0;
        was_active = 0;
        return;
    }
    if event == 4 {
        let mut stage: i32 = (frame as *mut i32).read_unaligned() / 1024;
        if initialized != 0 && (stage == 1 || stage == 2 || stage == 4 || stage == 5) {
            isles_complete(&raw mut profile);
            dirty = 1;
            persist(base, 0);
        }
        return;
    }
    if event == 2 {
        loading_profile = 0;
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(*(base.offset((0x1966c0 - 0x45 + 44) as isize,) as *mut i32)),
            0,
        );
        isles_defaults(
            &raw mut profile,
            ::core::mem::transmute::<isize, Option<unsafe extern "stdcall" fn() -> U>>(
                (base.offset(0x25c80_isize) as *mut i32).read_unaligned() as isize,
            )
            .unwrap_unchecked()() as IslesU32
                | 1 as IslesU32,
            0x49534c32 as IslesU32,
        );
        slot = 0;
        initialized = 1;
        dirty = 1;
        persist_error = 0;
        menu.open = 0;
        was_active = 0;
    } else if event == 1 {
        let mut target_0: i32 = (frame as *mut i32).read_unaligned() / 1024;
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(*(base.offset((0x1966c0 - 0x45 + 44) as isize,) as *mut i32)),
            0,
        );
        if loading_profile == 0 {
            isles_defaults(&raw mut profile, 1 as IslesU32, 1 as IslesU32);
            slot = 0;
            if isles_profile_load(base, target_0, &raw mut profile) != 0 {
                slot = target_0;
            }
        }
        loading_profile = 0;
        initialized = 1;
        dirty = 0;
        persist_error = 0;
        menu.open = 0;
        was_active = 0;
    } else if event == 3 {
        if initialized == 0 {
            isles_defaults(&raw mut profile, 1 as IslesU32, 1 as IslesU32);
            initialized = 1;
        }
        if (frame.offset(8_isize) as *mut i32).read_unaligned() <= 0 {
            persist_error = 1;
            return;
        }
        slot = (frame as *mut i32).read_unaligned() / 1024;
        dirty = 1;
        persist(base, 1);
    }
}
#[no_mangle]
/// # Safety
/// Call only on the game thread. `base` must address the supported, initialized
/// script image, with valid engine objects and function imports at its known offsets.
/// No Rust references may alias engine memory modified by this call or its callbacks.
/// `module` must be the loader-owned writable/executable 65536-byte allocation,
/// with a readable header and `size` bytes of loaded module data (at most 49152).
pub unsafe extern "C" fn isles_native_init(
    mut base: *mut i8,
    mut module: *mut u8,
    mut size: U,
) -> i32 {
    let mut h: *mut U = module as *mut U;
    let mut off: U = (h.offset(7_isize)).read_unaligned();
    let mut length: U = (h.offset(8_isize)).read_unaligned();
    let mut table: U = (h.offset(9_isize)).read_unaligned();
    let mut count: U = (h.offset(10_isize)).read_unaligned();
    if off < 64 as U
        || off > size
        || length != 0x2504 as U
        || length > size.wrapping_sub(off)
        || table > size
        || count > 64 as U
        || count.wrapping_mul(8 as U) > size.wrapping_sub(table)
    {
        return 0;
    }
    let mut native: *mut u8 = module.offset(off as isize);
    if (native.offset(0_isize)).read_unaligned() as i32 != 0x55
        || (native.offset(4_isize)).read_unaligned() as i32 != 0xe8
        || (native.offset(12_isize)).read_unaligned() as i32 != 0x81
        || (native.offset(13_isize)).read_unaligned() as i32 != 0xeb
    {
        return 0;
    }
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*(native.offset(14_isize) as *mut U)),
        (native.offset(9_isize) as U).wrapping_sub(base as U),
    );
    let mut rel: *mut U = module.offset(table as isize) as *mut U;
    let mut i: U = 0 as U;
    while i < count {
        let mut at: U = (rel.offset((2 as U).wrapping_mul(i) as isize)).read_unaligned();
        let mut target: U =
            (rel.offset((2 as U).wrapping_mul(i).wrapping_add(1 as U) as isize)).read_unaligned();
        if at > length.wrapping_sub(5 as U)
            || (native.offset(at as isize)).read_unaligned() as i32 != 0xe8
            || target < 0x3ab9d as U
            || target >= 0x280000 as U
        {
            return 0;
        }
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(*(native.offset(at as isize).offset(1_isize) as *mut U)),
            (base.offset(target as isize).offset(-0x45_isize) as U)
                .wrapping_sub(native.offset(at as isize).offset(5_isize) as U),
        );
        i = i.wrapping_add(1);
    }
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*(base.offset((0x1966c0 - 0x45 + 28) as isize,) as *mut i32)),
        native as i32,
    );
    isles_defaults(&raw mut profile, 1 as IslesU32, 1 as IslesU32);
    1
}
unsafe extern "C" fn mouse_position(mut base: *mut i8, mut x: *mut i32, mut y: *mut i32) -> i32 {
    let mut h: *mut i32 = (base.offset(0x27308_isize) as *mut *mut i32).read_unaligned();
    let mut rect: [i32; 4] = [0; 4];
    let mut point: [i32; 2] = [0; 2];
    if h.is_null()
        || (h).read_unaligned() == 0
        || ::core::mem::transmute::<
            isize,
            Option<unsafe extern "stdcall" fn(i32, *mut ::core::ffi::c_void) -> i32>,
        >((base.offset(0x25908_isize) as *mut i32).read_unaligned() as isize)
        .unwrap_unchecked()(
            (h).read_unaligned(),
            &raw mut rect as *mut i32 as *mut ::core::ffi::c_void,
        ) == 0
        || ::core::mem::transmute::<
            isize,
            Option<unsafe extern "stdcall" fn(*mut ::core::ffi::c_void) -> i32>,
        >((base.offset(0x2597c_isize) as *mut i32).read_unaligned() as isize)
        .unwrap_unchecked()(&raw mut point as *mut i32 as *mut ::core::ffi::c_void)
            == 0
        || ::core::mem::transmute::<
            isize,
            Option<unsafe extern "stdcall" fn(i32, *mut ::core::ffi::c_void) -> i32>,
        >((base.offset(0x26104_isize) as *mut i32).read_unaligned() as isize)
        .unwrap_unchecked()(
            (h).read_unaligned(),
            &raw mut point as *mut i32 as *mut ::core::ffi::c_void,
        ) == 0
        || rect[2_usize] <= 0
        || rect[3_usize] <= 0
    {
        return 0;
    }
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*x),
        point[0_usize] * 640 / rect[2_usize],
    );
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*y),
        point[1_usize] * 360 / rect[3_usize],
    );
    1
}
unsafe extern "C" fn activate(mut base: *mut i8, mut direction: i32) {
    if world_safe(base) == 0 {
        return;
    }
    if menu.page == ISLES_CONTROLS as i32
        && menu.row == 0
        && (base.offset((0x196690 - 0x45 + 12) as isize) as *mut i32).read_unaligned() != 0
        && profile.settings.features & ISLES_FREE_MOVEMENT as i32 as IslesU32 != 0
    {
        notice = b"Land Before Disabling Free Movement\0" as *const u8 as *const i8;
        return;
    }
    notice = ::core::ptr::null::<i8>();
    if menu.page == ISLES_ASSISTANCE as i32 && menu.row >= 0 && menu.row < 3 {
        let mut offsets: [i32; 3] = [S_player_health, S_player_stamina, 0x28698];
        let mut maximum: i32 = if menu.row == 0 {
            100 * 1024
        } else {
            (base.offset(0x27ff0_isize) as *mut i32).read_unaligned()
        };
        if isles_boost_native(
            &raw mut profile,
            base.offset(offsets[menu.row as usize] as isize) as *mut i32,
            maximum,
            menu.row as IslesBoost,
            ((base.offset(0x28680_isize) as *mut i32).read_unaligned() > 0) as i32,
        ) != 0
        {
            notice = b"Movement Speed Penalty: +1 Minute\0" as *const u8 as *const i8;
            dirty = 1;
            persist(base, 0);
        } else if profile.god_mode != 0 {
            notice = b"Boosts Are Unavailable In God Mode\0" as *const u8 as *const i8;
        } else {
            notice = if menu.row == 0 {
                b"HP Is Full - No Boost Used\0" as *const u8 as *const i8
            } else if menu.row == 1 {
                b"Stamina Is Full - No Boost Used\0" as *const u8 as *const i8
            } else {
                b"Silver Is At Its Limit\0" as *const u8 as *const i8
            };
        }
        return;
    }
    if menu.page == ISLES_ASSISTANCE as i32 && menu.row == 3 {
        let mut cleansed: i32 = isles_cleanse_native(&raw mut profile, base);
        if cleansed == 2 {
            notice = b"Ailment Indicators Refreshed - No Penalty\0" as *const u8 as *const i8;
        } else if cleansed != 0 {
            notice = if profile.god_mode != 0 {
                b"Ailments Cleansed - Energy Restored\0" as *const u8 as *const i8
            } else {
                b"Ailments Cleansed - Penalty: +1 Minute\0" as *const u8 as *const i8
            };
            dirty = 1;
            persist(base, 0);
        } else {
            notice = b"No Ailments - Energy Already Full\0" as *const u8 as *const i8;
        }
        return;
    }
    if menu.page == ISLES_ASSISTANCE as i32 && menu.row == 4 {
        if isles_set_god(&raw mut profile, (profile.god_mode == 0) as i32) != 0 {
            dirty = 1;
            persist(base, 0);
        }
        return;
    }
    let mut unused: IslesResources = IslesResources {
        health: 0,
        max_health: 0,
        stamina: 0,
        max_stamina: 0,
        silver: 0,
    };
    let mut request: IslesRequest =
        isles_menu_activate(&raw mut menu, &raw mut profile, &raw mut unused, direction);
    #[cfg(feature = "debug-tools")]
    if request.kind == crate::debug_travel::COMMAND {
        if (base.add(0x2868c) as *const i32).read_unaligned() != 0
            || (base.add(0x196690 - 0x45 + 12) as *const i32).read_unaligned() != 0
        {
            notice = c"Land / Leave Boat Before Travel".as_ptr();
        } else {
            close_menu(base);
            travel_pending = request.value + 1;
        }
        return;
    }
    if request.kind == ISLES_CLOSE {
        close_menu(base);
        return;
    }
    if request.kind == ISLES_SAVE_SETTINGS {
        dirty = 1;
        persist(base, 0);
    }
    if request.kind == ISLES_SPAWN && isles_can_spawn(&raw mut profile, request.value) != 0 {
        isles_spawn_native(base, request.value);
        notice = isles_spawn_message();
    }
    if request.kind == ISLES_SET_TIME {
        let mut height: i32 = 0;
        let mut dir: i32 = 0;
        let mut sun: *mut i8 =
            (base.offset(0x26cc8_isize) as *mut *mut i32).read_unaligned() as *mut i8;
        if !sun.is_null()
            && isles_clock_phase_minutes(request.value, &raw mut height, &raw mut dir) != 0
        {
            core::ptr::write_unaligned(
                core::ptr::addr_of_mut!(*(sun.offset(24_isize) as *mut i32)),
                height,
            );
            core::ptr::write_unaligned(
                core::ptr::addr_of_mut!(*(sun.offset(152_isize) as *mut i32)),
                dir,
            );
            core::ptr::write_unaligned(
                core::ptr::addr_of_mut!(*(base.offset(0x2a498_isize) as *mut i32)),
                height,
            );
            core::ptr::write_unaligned(
                core::ptr::addr_of_mut!(*(base.offset(0x2a484_isize) as *mut i32)),
                dir,
            );
            core::ptr::write_unaligned(
                core::ptr::addr_of_mut!(*(base.offset(0x267f4_isize) as *mut i32)),
                1024,
            );
            menu.clock_adjusted = 0;
            menu.clock_base_hour = menu.clock_hour;
        }
    }
}
#[no_mangle]
/// # Safety
/// Call only on the game thread. `base` must address the supported, initialized
/// script image, with valid engine objects and function imports at its known offsets.
/// No Rust references may alias engine memory modified by this call or its callbacks.
/// `frame` must be the writable saved-register frame for the corresponding
/// assembly hook; null is allowed only for entry paths that do not access it.
pub unsafe extern "C" fn isles_native_frame(mut base: *mut i8, mut frame: *mut i8) {
    crate::levers::lever_frame(base);
    isles_options_audio(base);
    let mut now: U = ::core::mem::transmute::<isize, Option<unsafe extern "stdcall" fn() -> U>>(
        (base.offset(0x25c80_isize) as *mut i32).read_unaligned() as isize,
    )
    .unwrap_unchecked()();
    if initialized == 0 {
        let mut pending: i32 =
            (base.offset((0x1966c0 - 0x45 + 32) as isize) as *mut i32).read_unaligned();
        let mut target: i32 =
            (base.offset((0x1966c0 - 0x45 + 36) as isize) as *mut i32).read_unaligned();
        if pending != 0 {
            isles_native_event(
                base,
                &raw mut target as *mut i8,
                if pending == 3 { 1 } else { pending },
            );
        }
        if initialized == 0 {
            let mut target_0: i32 = (base.offset(0x2901c_isize) as *mut i32).read_unaligned();
            isles_native_event(base, &raw mut target_0 as *mut i8, 1);
        }
        last_persist = now;
        last_tick = last_persist;
    }
    let mut focused: i32 = down(base, S_window_focus);
    let mut buttons = 0;
    // Same F6/Escape/arrows/Enter/mouse bit order, compact offset table.
    for (bit, offset) in [
        0x7d68u16, 0x7d40, 0x7d18, 0x7d0c, 0x7d10, 0x7d14, 0x7d38, 0x809c,
    ]
    .into_iter()
    .enumerate()
    {
        buttons |= down(base, 0x20000 + offset as i32) << bit;
    }
    let mut pressed: i32 = if focused != 0 { buttons & !previous } else { 0 };
    previous = buttons;
    if buttons & (1 | 2 | 64 | 128) == 0 {
        guard = 0;
    }
    let mut painter: IslesPainter = IslesPainter {
        context: base as *mut ::core::ffi::c_void,
        text: Some(
            paint_text
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    i32,
                    i32,
                    *const i8,
                    i32,
                    i32,
                ) -> (),
        ),
        background: Some(
            paint_background
                as unsafe extern "C" fn(*mut ::core::ffi::c_void, i32, i32, i32, i32) -> (),
        ),
        slider: Some(
            paint_slider
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    i32,
                    i32,
                    i32,
                    i32,
                    i32,
                    i32,
                    i32,
                ) -> (),
        ),
    };
    let mut x: i32 = 0;
    let mut y: i32 = 0;
    let mut mouse_ok: i32 = (focused != 0
        && isles_feature(ISLES_MENU_MOUSE) != 0
        && mouse_position(base, &raw mut x, &raw mut y) != 0) as i32;
    if menu.open == 0 && (base.offset(0x2803c_isize) as *mut i32).read_unaligned() == 4096 {
        paint_text(
            base as *mut ::core::ffi::c_void,
            100,
            230,
            if (base.offset(0x272e0_isize) as *mut i32).read_unaligned() != 0 {
                b"Mod Settings [F6]\0" as *const u8 as *const i8
            } else {
                b"Mod Settings: load a game first\0" as *const u8 as *const i8
            },
            (mouse_ok != 0 && (100..540).contains(&x) && (230..250).contains(&y)) as i32,
            ((base.offset(0x272e0_isize) as *mut i32).read_unaligned() == 0) as i32,
        );
        if mouse_ok != 0
            && pressed & 128 != 0
            && (100..540).contains(&x)
            && (230..250).contains(&y)
            && world_safe(base) != 0
        {
            open_menu(base);
        }
    }
    let mut shortcut_pressed: i32 = -(1);
    let mut i: i32 = 0;
    while i < ISLES_SHORTCUT_COUNT {
        let mut held: i32 =
            (focused != 0 && down(base, isles_shortcuts[i as usize].offset()) != 0) as i32;
        if held != 0 && shortcut_held[i as usize] == 0 {
            shortcut_pressed = i;
        }
        shortcut_held[i as usize] = held as u8;
        i += 1;
    }
    if pressed & 1 != 0 {
        if menu.open != 0 {
            close_menu(base);
        } else if world_safe(base) != 0 {
            open_menu(base);
        }
    }
    if menu.open != 0 {
        if menu.clock_adjusted == 0 {
            let mut minutes: i32 = isles_clock_minutes(
                (base.offset(0x2a498_isize) as *mut i32).read_unaligned(),
                (base.offset(0x2a484_isize) as *mut i32).read_unaligned(),
            );
            menu.clock_base_hour = minutes / 60;
            menu.clock_hour = menu.clock_base_hour;
            menu.clock_minute = minutes % 60;
        }
        if world_safe(base) == 0 {
            close_menu(base);
        } else if menu.binding != 0 {
            if pressed & 2 != 0 {
                menu.binding = 0;
                notice = ::core::ptr::null::<i8>();
                guard = 1;
            } else if shortcut_pressed >= 0 {
                let mut other: i32 = if menu.binding == 1 {
                    profile.settings.lighting_key
                } else {
                    profile.settings.flight_key
                };
                if shortcut_pressed == other {
                    notice = b"Key Already Used By The Other Shortcut\0" as *const u8 as *const i8;
                } else {
                    if menu.binding == 1 {
                        profile.settings.flight_key = shortcut_pressed;
                    } else {
                        profile.settings.lighting_key = shortcut_pressed;
                    }
                    menu.binding = 0;
                    notice = ::core::ptr::null::<i8>();
                    dirty = 1;
                    persist(base, 0);
                    guard = 1;
                }
            }
        } else if pressed & 2 != 0 {
            close_menu(base);
        } else {
            if pressed & 4 != 0 {
                isles_menu_move(&raw mut menu, -(1));
            }
            if pressed & 8 != 0 {
                isles_menu_move(&raw mut menu, 1);
            }
            let mut hit: i32 = isles_menu_hit(&raw mut menu, x, y);
            if mouse_ok != 0
                && slider_drag == 0
                && mouse_initialized != 0
                && (x != mx || y != my || pressed & 128 != 0)
                && hit >= 0
            {
                menu.row = hit;
            }
            if guard == 0
                && pressed & (16 | 32 | 64) != 0
                && !(cfg!(feature = "debug-tools")
                    && menu.page == 4
                    && menu.row < 8
                    && pressed & 64 == 0)
            {
                activate(base, if pressed & 16 != 0 { -(1) } else { 1 });
            }
            if guard == 0 && mouse_ok != 0 && pressed & 128 != 0 && hit >= 0 {
                let mut slider_x: i32 = isles_menu_row_x(&raw mut menu, menu.row) + 5;
                if menu.page == ISLES_CONTROLS as i32
                    && (menu.row == 2 || menu.row == 4 || menu.row == 5)
                    && x >= slider_x
                    && x <= slider_x + 180
                    && y >= isles_menu_row_y(&raw mut menu, menu.row) + 15
                {
                    slider_drag = menu.row + 1;
                } else {
                    activate(base, 1);
                }
            }
            if slider_drag != 0 {
                if mouse_ok != 0 && buttons & 128 != 0 {
                    menu.row = slider_drag - 1;
                    if isles_menu_slider(&raw mut menu, &raw mut profile, x) != 0 {
                        dirty = 1;
                        notice = ::core::ptr::null::<i8>();
                    }
                } else {
                    slider_drag = 0;
                    persist(base, 0);
                }
            }
            mx = x;
            my = y;
            mouse_initialized = mouse_ok;
        }
        if menu.open != 0 {
            core::ptr::write_unaligned(
                core::ptr::addr_of_mut!(*(base.offset(0x2803c_isize) as *mut i32)),
                10 * 1024,
            );
            isles_menu_render(&raw mut menu, &raw mut profile, painter);
            paint_text(
                base as *mut ::core::ffi::c_void,
                82,
                ISLES_FOOTER_Y as i32,
                if !notice.is_null() {
                    notice
                } else if persist_error != 0 {
                    b"Could Not Save Settings - Retrying\0" as *const u8 as *const i8
                } else if menu.binding != 0 {
                    b"Press A Shortcut Key - Escape Cancels\0" as *const u8 as *const i8
                } else {
                    b"Arrows / Enter / Mouse - F6 / Escape Closes\0" as *const u8 as *const i8
                },
                0,
                persist_error,
            );
        }
    }
    let mut repeat_ok: i32 = (menu.open != 0
        && focused != 0
        && guard == 0
        && menu.binding == 0
        && menu.page == ISLES_ASSISTANCE as i32
        && menu.row >= 0
        && menu.row < 3
        && profile.god_mode == 0
        && world_safe(base) != 0) as i32;
    if isles_repeat_poll(
        &raw mut boost_repeat,
        now as u32,
        buttons & 64,
        pressed & 64,
        menu.row,
        repeat_ok,
    ) != 0
    {
        activate(base, 1);
    }
    let mut activity: IslesActivity = IslesActivity {
        loaded: (base.offset(0x272e0_isize) as *mut i32).read_unaligned(),
        alive: ((base.offset(0x28680_isize) as *mut i32).read_unaligned() > 0) as i32,
        focused,
        menu: ((base.offset(0x2803c_isize) as *mut i32).read_unaligned() != 0
            || (base.offset(0x275c0_isize) as *mut i32).read_unaligned() != 0
            || (base.offset(0x27f4c_isize) as *mut i32).read_unaligned() != 0
            || panel_shown(base, S_quest_pan) != 0
            || panel_shown(base, S_config_pan) != 0
            || panel_shown(base, 0x2688c) != 0
            || panel_shown(base, 0x26890) != 0) as i32,
        loading: (base.offset(0x27eac_isize) as *mut i32).read_unaligned(),
        dialogue: (panel_shown(base, S_dialogue_pan) != 0 || panel_shown(base, S_intro_pan) != 0)
            as i32,
    };
    let mut elapsed: U = now.wrapping_sub(last_tick);
    last_tick = now;
    let mut active: i32 = isles_active(activity);
    if profile.god_mode != 0 && profile.completed != 0 {
        profile.penalty_ms = 0 as IslesU32;
    }
    if active != 0 && was_active != 0 && elapsed <= 1000 as U && profile.penalty_ms != 0 {
        isles_tick(&raw mut profile, elapsed as IslesU32, activity);
        dirty = 1;
    }
    was_active = active;
    if dirty != 0 && now.wrapping_sub(last_persist) >= 5000 as U {
        persist(base, 0);
        last_persist = now;
    }
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*(base.offset((0x1966c0 - 0x45 + 40) as isize,) as *mut i32)),
        isles_penalized(&raw mut profile),
    );
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*(base.offset((0x1966c0 - 0x45 + 44) as isize,) as *mut i32)),
        (profile.god_mode != 0
            && profile.completed != 0
            && loading_profile == 0
            && (base.offset(0x27eac_isize) as *mut i32).read_unaligned() == 0) as i32,
    );
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*(base.offset((0x1966c0 - 0x45 + 16) as isize,) as *mut i32)),
        menu.open,
    );
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*(base.offset((0x1966c0 - 0x45 + 20) as isize,) as *mut i32)),
        profile.settings.features as i32,
    );
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*(base.offset((0x1966c0 - 0x45 + 24) as isize,) as *mut i32)),
        profile.settings.pitch_limit,
    );
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*(base.offset(0x38ec8_isize) as *mut i32)),
        if isles_feature(ISLES_MINIMAP_BELOW) != 0 {
            -(500)
        } else {
            500
        },
    );
    if (base.offset(0x272e0_isize) as *mut i32).read_unaligned() != 0 {
        isles_hud_render(&raw mut profile, painter);
    }
    crate::inventory::inventory_frame(base);
    if !frame.is_null() {
        controller(base, frame);
        if (base.offset((0x196600 - 0x45 + 4) as isize) as *mut i32).read_unaligned() == 0 {
            {
                let address = core::ptr::addr_of_mut!(
                    *(base.offset((0x1966c0 - 0x45 + 20) as isize,) as *mut i32)
                );
                core::ptr::write_unaligned(
                    address,
                    (address).read_unaligned() & !(ISLES_FREE_MOVEMENT as i32),
                );
            };
        }
    }
    #[cfg(feature = "debug-tools")]
    if travel_pending != 0 && !frame.is_null() {
        let destination = travel_pending - 1;
        travel_pending = 0;
        if world_safe(base) != 0 {
            crate::debug_travel::debug_travel(base, destination);
        }
    }
}
