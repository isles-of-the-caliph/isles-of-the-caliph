use crate::shortcuts::isles_shortcuts;
use crate::types::*;
// Rust port of the verified 1.3.4 adapter. Engine calls run on the game thread.
extern "C" {
    fn isles_defaults(p: *mut IslesProfile, id_lo: IslesU32, id_hi: IslesU32);
    fn isles_boost(p: *mut IslesProfile, r: *mut IslesResources, kind: IslesBoost) -> i32;
    fn isles_set_god(p: *mut IslesProfile, enabled: i32) -> i32;
    fn isles_can_spawn(p: *const IslesProfile, enemy_type: i32) -> i32;
    fn isles_timer(p: *const IslesProfile, out: *mut i8) -> i32;
    fn isles_enemy_name(index: i32) -> *const i8;
}

pub const ISLES_MINIMAP_BELOW: IslesFeature = 64;
// Inverted for compatibility: existing profiles retain normal billboards.
pub const ISLES_FIXED_FLORA: IslesFeature = 128;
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

pub const ISLES_CATALOG_COUNT: i32 = 15;
const PAGE_COUNT: i32 = 4 + cfg!(feature = "debug-tools") as i32;

#[inline(never)]
unsafe extern "C" fn copy(mut out: *mut i8, mut s: *const i8) {
    loop {
        let fresh0 = s;
        s = s.offset(1);
        let fresh1 = out;
        out = out.offset(1);
        *fresh1 = *fresh0;
        if !(*fresh1 != 0) {
            break;
        }
    }
}
#[inline(never)]
unsafe extern "C" fn number(mut out: *mut i8, mut n: i32) {
    // A u32 has at most ten digits. Build backwards in a fixed stack buffer;
    // the pointer remains in bounds even for i32::MIN.
    let mut digits = [0_i8; 11];
    let end = digits.as_mut_ptr().add(10);
    let mut cursor = end;
    let mut magnitude = n.unsigned_abs();
    if n < 0 {
        *out = b'-' as i8;
        out = out.add(1);
    }
    loop {
        cursor = cursor.sub(1);
        *cursor = (b'0' + (magnitude % 10) as u8) as i8;
        magnitude /= 10;
        if magnitude == 0 {
            break;
        }
    }
    copy(out, cursor);
}
#[inline(never)]
unsafe extern "C" fn append(mut out: *mut i8, mut s: *const i8) {
    while *out != 0 {
        out = out.offset(1);
    }
    copy(out, s);
}
#[inline(never)]
unsafe extern "C" fn value(mut out: *mut i8, mut label: *const i8, mut n: i32) {
    copy(out, label);
    while *out != 0 {
        out = out.offset(1);
    }
    number(out, n);
}
#[no_mangle]
/// # Safety
/// `m` must point to an initialized, aligned IslesMenu, valid for exclusive writing
/// throughout this call.
/// `p` must point to an initialized, aligned IslesProfile, valid for reading
/// throughout this call.
/// Writable arguments must not overlap other arguments or live references.
pub unsafe extern "C" fn isles_menu_open(mut m: *mut IslesMenu, mut p: *const IslesProfile) {
    (*m).open = 1;
    (*m).clock_adjusted = 0;
    (*m).movement_enabled =
        ((*p).settings.features & ISLES_FREE_MOVEMENT as i32 as IslesU32 != 0) as i32;
    if isles_menu_selectable(m, (*m).row) == 0 {
        (*m).row = 0;
    }
    (*m).previous_buttons = 0;
    (*m).binding = 0;
}
#[no_mangle]
/// # Safety
/// `m` must point to an initialized, aligned IslesMenu, valid for exclusive writing
/// throughout this call.
/// Writable arguments must not overlap other arguments or live references.
pub unsafe extern "C" fn isles_menu_cancel(mut m: *mut IslesMenu) {
    (*m).open = 0;
}
#[no_mangle]
/// # Safety
/// `m` must point to an initialized, aligned IslesMenu, valid for exclusive writing
/// throughout this call.
/// `p` must point to an initialized, aligned IslesProfile, valid for exclusive writing
/// throughout this call.
/// `r` must point to an initialized, aligned IslesResources, valid for exclusive writing
/// throughout this call.
/// Writable arguments must not overlap other arguments or live references.
pub unsafe extern "C" fn isles_menu_activate(
    mut m: *mut IslesMenu,
    mut p: *mut IslesProfile,
    mut r: *mut IslesResources,
    mut dir: i32,
) -> IslesRequest {
    let mut q: IslesRequest = IslesRequest {
        kind: ISLES_NONE,
        value: 0,
    };
    if (*m).open == 0 || isles_menu_selectable(m, (*m).row) == 0 {
        return q;
    }
    dir = if dir < 0 { -(1) } else { 1 };
    if (*m).row == 8 {
        (*m).page = ((*m).page + dir + PAGE_COUNT) % PAGE_COUNT;
        return q;
    }
    if (*m).row == 9 {
        let mut defaults: IslesProfile = IslesProfile {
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
        isles_defaults(&raw mut defaults, 1 as IslesU32, 1 as IslesU32);
        (*p).settings = defaults.settings;
        (*m).movement_enabled = 1;
        q.kind = ISLES_SAVE_SETTINGS;
        return q;
    }
    if (*m).row == 10 {
        (*m).open = 0;
        q.kind = ISLES_CLOSE;
        return q;
    }
    #[cfg(feature = "debug-tools")]
    if (*m).page == crate::debug_travel::PAGE {
        q.kind = crate::debug_travel::COMMAND;
        q.value = (*m).row;
        return q;
    }
    if (*m).page == ISLES_CONTROLS as i32 {
        match (*m).row {
            0 => {
                (*m).movement_enabled =
                    ((*p).settings.features & ISLES_FREE_MOVEMENT as i32 as IslesU32 == 0) as i32;
                (*p).settings.features &=
                    !(ISLES_FREE_MOVEMENT as i32 | ISLES_MOUSE_LOOK as i32) as IslesU32;
                if (*m).movement_enabled != 0 {
                    (*p).settings.features |=
                        (ISLES_FREE_MOVEMENT as i32 | ISLES_MOUSE_LOOK as i32) as IslesU32;
                }
            }
            2 => {
                (*p).settings.sensitivity_milli += dir * 10;
                (*p).settings.sensitivity_milli = (*p).settings.sensitivity_milli.clamp(1, 2000);
            }
            3 => {
                (*p).settings.invert_y = ((*p).settings.invert_y == 0) as i32;
            }
            4 => {
                (*p).settings.pitch_limit += dir * 5;
                (*p).settings.pitch_limit = (*p).settings.pitch_limit.clamp(0, 80);
            }
            5 => {
                (*p).settings.speed_milli += dir * 1000;
                (*p).settings.speed_milli = (*p).settings.speed_milli.clamp(1000, 128000);
            }
            6 => {
                (*p).settings.features ^= ISLES_MENU_MOUSE as i32 as IslesU32;
            }
            7 => {
                (*p).settings.features ^= ISLES_CURSOR_CAPTURE as i32 as IslesU32;
            }
            _ => {}
        }
    } else if (*m).page == ISLES_WORLD as i32 {
        match (*m).row {
            0 | 1 => (*m).binding = (*m).row + 1,
            2 | 5 => {
                (*p).settings.features ^= ISLES_MINIMAP_BELOW << ((*m).row == 5) as u32;
                q.kind = ISLES_SAVE_SETTINGS;
            }
            3 => {
                (*m).clock_hour = ((*m).clock_hour + dir + 24) % 24;
                (*m).clock_adjusted = 1;
            }
            4 => {
                q.kind = ISLES_SET_TIME;
                q.value = (*m).clock_hour * 60 + (*m).clock_minute;
            }
            _ => {}
        }
    } else if (*m).page == ISLES_ASSISTANCE as i32 {
        if (*m).row >= 0 && (*m).row <= 2 {
            isles_boost(p, r, (*m).row as IslesBoost);
        } else if (*m).row == 3 {
            q.kind = ISLES_CLEANSE;
        } else if (*m).row == 4 {
            isles_set_god(p, ((*p).god_mode == 0) as i32);
        }
    } else if (*m).page == ISLES_ENEMIES as i32 {
        if (*m).row == 0 {
            (*m).enemy_type = ((*m).enemy_type + dir + ISLES_CATALOG_COUNT) % ISLES_CATALOG_COUNT;
        } else if (*m).row == 1 && isles_can_spawn(p, (*m).enemy_type) != 0 {
            q.kind = ISLES_SPAWN;
            q.value = (*m).enemy_type;
        }
    }
    if (*m).page == ISLES_CONTROLS as i32 {
        q.kind = ISLES_SAVE_SETTINGS;
    }
    q
}
#[no_mangle]
/// # Safety
/// `m` must point to an initialized, aligned IslesMenu, valid for reading
/// throughout this call.
/// Writable arguments must not overlap other arguments or live references.
pub unsafe extern "C" fn isles_menu_row_x(mut m: *const IslesMenu, mut row: i32) -> i32 {
    if row >= 8 {
        return if row == 8 {
            82
        } else if row == 9 {
            310
        } else {
            510
        };
    }
    #[cfg(feature = "debug-tools")]
    if (*m).page == crate::debug_travel::PAGE {
        return 82 + (row / 4) * 248;
    }
    if (*m).page == ISLES_CONTROLS as i32 && (2..=5).contains(&row) {
        330
    } else {
        82
    }
}
#[no_mangle]
/// # Safety
/// `m` must point to an initialized, aligned IslesMenu, valid for reading
/// throughout this call.
/// Writable arguments must not overlap other arguments or live references.
pub unsafe extern "C" fn isles_menu_row_y(mut m: *const IslesMenu, mut row: i32) -> i32 {
    if row >= 8 {
        return ISLES_MENU_Y as i32 + 163;
    }
    #[cfg(feature = "debug-tools")]
    if (*m).page == crate::debug_travel::PAGE {
        return ISLES_ROW_Y as i32 + (row % 4) * 26;
    }
    if (*m).page == ISLES_CONTROLS as i32 {
        let mut index: i32 = if row >= 6 {
            row - 6
        } else if row == 0 {
            2
        } else {
            row - 2
        };
        return ISLES_ROW_Y as i32 + index * 29;
    }
    ISLES_ROW_Y as i32 + row * 18
}
#[no_mangle]
/// # Safety
/// `m` must point to an initialized, aligned IslesMenu, valid for reading
/// throughout this call.
/// Writable arguments must not overlap other arguments or live references.
pub unsafe extern "C" fn isles_menu_hit(mut m: *const IslesMenu, mut x: i32, mut y: i32) -> i32 {
    let mut row: i32 = 0;
    while row < 11 {
        let mut rx: i32 = isles_menu_row_x(m, row);
        let mut ry: i32 = isles_menu_row_y(m, row);
        let mut width: i32 = if row == 10 {
            60
        } else if row >= 8 {
            190
        } else if (*m).page == ISLES_CONTROLS as i32
            || cfg!(feature = "debug-tools") && (*m).page == 4
        {
            232
        } else {
            470
        };
        let mut height: i32 = if row < 8 && (*m).page == ISLES_CONTROLS as i32 {
            29
        } else {
            18
        };
        if isles_menu_selectable(m, row) != 0
            && x >= rx
            && x < rx + width
            && y >= ry
            && y < ry + height
        {
            return row;
        }
        row += 1;
    }
    -(1)
}
#[no_mangle]
/// # Safety
/// `m` must point to an initialized, aligned IslesMenu, valid for reading
/// throughout this call.
/// Writable arguments must not overlap other arguments or live references.
pub unsafe extern "C" fn isles_menu_selectable(mut m: *const IslesMenu, mut row: i32) -> i32 {
    if (8..=10).contains(&row) {
        return 1;
    }
    if (*m).page == ISLES_CONTROLS as i32 {
        return (row == 0
            || row == 6
            || row == 7
            || (*m).movement_enabled != 0 && (2..=5).contains(&row)) as i32;
    }
    #[cfg(feature = "debug-tools")]
    if (*m).page == crate::debug_travel::PAGE {
        return (0..crate::debug_travel::COUNT).contains(&row) as i32;
    }
    let mut count: i32 = if (*m).page == ISLES_WORLD as i32 {
        6
    } else if (*m).page == ISLES_ASSISTANCE as i32 {
        5
    } else {
        2
    };
    (row >= 0 && row < count) as i32
}
#[no_mangle]
/// # Safety
/// `m` must point to an initialized, aligned IslesMenu, valid for exclusive writing
/// throughout this call.
/// Writable arguments must not overlap other arguments or live references.
pub unsafe extern "C" fn isles_menu_move(mut m: *mut IslesMenu, mut direction: i32) {
    if (*m).page == ISLES_CONTROLS as i32 {
        static mut order: [u8; 10] = [6, 7, 0, 2, 3, 4, 5, 8, 9, 10];
        let mut index: i32 = 0;
        let mut i: i32 = 0;
        while i < 10 {
            if order[i as usize] as i32 == (*m).row {
                index = i;
            }
            i += 1;
        }
        loop {
            index = (index + (if direction < 0 { 9 } else { 1 })) % 10;
            if !(isles_menu_selectable(m, order[index as usize] as i32) == 0) {
                break;
            }
        }
        (*m).row = order[index as usize] as i32;
    } else {
        loop {
            (*m).row = ((*m).row + (if direction < 0 { 10 } else { 1 })) % 11;
            if !(isles_menu_selectable(m, (*m).row) == 0) {
                break;
            }
        }
    };
}
#[no_mangle]
/// # Safety
/// `m` must point to an initialized, aligned IslesMenu, valid for exclusive writing
/// throughout this call.
/// `p` must point to an initialized, aligned IslesProfile, valid for exclusive writing
/// throughout this call.
/// Writable arguments must not overlap other arguments or live references.
pub unsafe extern "C" fn isles_menu_slider(
    mut m: *mut IslesMenu,
    mut p: *mut IslesProfile,
    mut x: i32,
) -> i32 {
    if (*m).movement_enabled == 0
        || (*m).page != ISLES_CONTROLS as i32
        || (*m).row != 2 && (*m).row != 4 && (*m).row != 5
    {
        return 0;
    }
    x -= isles_menu_row_x(m, (*m).row) + 5;
    x = x.clamp(0, 180);
    let mut v: *mut i32 = if (*m).row == 2 {
        &raw mut (*p).settings.sensitivity_milli
    } else if (*m).row == 4 {
        &raw mut (*p).settings.pitch_limit
    } else {
        &raw mut (*p).settings.speed_milli
    };
    let mut next: i32 = if (*m).row == 2 {
        1 + x * 1999 / 180
    } else if (*m).row == 4 {
        x * 80 / 180
    } else {
        (1 + x * 127 / 180) * 1000
    };
    if *v == next {
        return 0;
    }
    *v = next;
    1
}
#[inline(never)]
unsafe extern "C" fn toggle(mut s: *mut i8, mut label: *const i8, mut on: i32) {
    copy(s, label);
    append(
        s,
        if on != 0 {
            b"On\0" as *const u8 as *const i8
        } else {
            b"Off\0" as *const u8 as *const i8
        },
    );
}
#[no_mangle]
/// # Safety
/// `m` must point to an initialized, aligned IslesMenu, valid for reading
/// throughout this call.
/// `p` must point to an initialized, aligned IslesProfile, valid for reading
/// throughout this call.
/// Writable arguments must not overlap other arguments or live references.
/// Painter callbacks must be valid for `paint.context`; background and text
/// callbacks must be present. Callbacks must not retain temporary text pointers
/// or mutate the input menu/profile while rendering.
pub unsafe extern "C" fn isles_menu_render(
    mut m: *const IslesMenu,
    mut p: *const IslesProfile,
    mut paint: IslesPainter,
) {
    if (*m).open == 0 {
        return;
    }
    paint.background.unwrap_unchecked()(
        paint.context,
        ISLES_MENU_X as i32,
        ISLES_MENU_Y as i32,
        ISLES_MENU_W as i32,
        ISLES_MENU_H as i32,
    );
    #[cfg(feature = "debug-tools")]
    const PAGE_NAMES: &[u8] = b"Movement\0Environment\0Cheats\0Enemies\0Debug Trips\0";
    #[cfg(not(feature = "debug-tools"))]
    const PAGE_NAMES: &[u8] = b"Movement\0Environment\0Cheats\0Enemies\0";
    const PAGE_OFFSETS: [u8; 5] = [0, 9, 21, 28, 36];
    let mut heading: [i8; 64] = [0; 64];
    copy(
        &raw mut heading as *mut i8,
        b"Isles of the Caliph - \0" as *const u8 as *const i8,
    );
    append(
        &raw mut heading as *mut i8,
        PAGE_NAMES
            .as_ptr()
            .add(*PAGE_OFFSETS.as_ptr().add((*m).page as usize) as usize)
            .cast(),
    );
    paint.text.unwrap_unchecked()(
        paint.context,
        82,
        ISLES_MENU_Y as i32 + 24,
        &raw mut heading as *mut i8,
        0,
        0,
    );
    paint.text.expect("non-null function pointer")(
        paint.context,
        454,
        ISLES_FOOTER_Y as i32,
        b"v0.1.23 [Alpha]\0" as *const u8 as *const i8,
        0,
        0,
    );
    let mut row: i32 = 0;
    while row < 11 {
        if !((*m).page == ISLES_CONTROLS as i32 && isles_menu_selectable(m, row) == 0) {
            let mut text: [i8; 96] = [0; 96];
            text[0_usize] = 0_i8;
            let mut disabled: i32 = 0;
            if row == 8 {
                copy(
                    &raw mut text as *mut i8,
                    b"Previous / Next Page\0" as *const u8 as *const i8,
                );
            } else if row == 9 {
                copy(
                    &raw mut text as *mut i8,
                    b"Restore Defaults\0" as *const u8 as *const i8,
                );
            } else if row == 10 {
                copy(
                    &raw mut text as *mut i8,
                    b"Close\0" as *const u8 as *const i8,
                );
            } else if (*m).page == ISLES_CONTROLS as i32 {
                match row {
                    0 => {
                        toggle(
                            &raw mut text as *mut i8,
                            b"Free Movement: \0" as *const u8 as *const i8,
                            ((*p).settings.features & ISLES_FREE_MOVEMENT as i32 as IslesU32)
                                as i32,
                        );
                    }
                    2 => {
                        value(
                            &raw mut text as *mut i8,
                            b"Sensitivity: \0" as *const u8 as *const i8,
                            (*p).settings.sensitivity_milli,
                        );
                    }
                    3 => {
                        toggle(
                            &raw mut text as *mut i8,
                            b"Invert Vertical Look: \0" as *const u8 as *const i8,
                            (*p).settings.invert_y,
                        );
                    }
                    4 => {
                        value(
                            &raw mut text as *mut i8,
                            b"Vertical Look Limit: \0" as *const u8 as *const i8,
                            (*p).settings.pitch_limit,
                        );
                    }
                    5 => {
                        value(
                            &raw mut text as *mut i8,
                            b"Free Movement Speed: \0" as *const u8 as *const i8,
                            (*p).settings.speed_milli / 1000,
                        );
                    }
                    6 => {
                        toggle(
                            &raw mut text as *mut i8,
                            b"Mouse In Menus: \0" as *const u8 as *const i8,
                            ((*p).settings.features & ISLES_MENU_MOUSE as i32 as IslesU32) as i32,
                        );
                    }
                    7 => {
                        toggle(
                            &raw mut text as *mut i8,
                            b"Capture Cursor: \0" as *const u8 as *const i8,
                            ((*p).settings.features & ISLES_CURSOR_CAPTURE as i32 as IslesU32)
                                as i32,
                        );
                    }
                    _ => {}
                }
            } else if (*m).page == ISLES_WORLD as i32 {
                match row {
                    0 | 1 => {
                        copy(
                            &raw mut text as *mut i8,
                            if row == 0 {
                                c"Flight Shortcut: ".as_ptr()
                            } else {
                                c"Lighting Shortcut: ".as_ptr()
                            },
                        );
                        append(
                            &raw mut text as *mut i8,
                            if (*m).binding == row + 1 {
                                c"Press A Key...".as_ptr()
                            } else {
                                isles_shortcuts[if row == 0 {
                                    (*p).settings.flight_key
                                } else {
                                    (*p).settings.lighting_key
                                } as usize]
                                    .name()
                            },
                        );
                    }
                    2 | 5 => {
                        let flora = row == 5;
                        toggle(
                            &raw mut text as *mut i8,
                            if flora {
                                c"Flora Faces Player: ".as_ptr()
                            } else {
                                c"Minimap Below World: ".as_ptr()
                            },
                            (((*p).settings.features
                                & if flora {
                                    ISLES_FIXED_FLORA
                                } else {
                                    ISLES_MINIMAP_BELOW
                                }
                                != 0)
                                != flora) as i32,
                        );
                    }
                    3 => {
                        let mut clock: [i8; 6] = [
                            ('0' as i32 + (*m).clock_hour / 10) as i8,
                            ('0' as i32 + (*m).clock_hour % 10) as i8,
                            ':' as i8,
                            ('0' as i32 + (*m).clock_minute / 10) as i8,
                            ('0' as i32 + (*m).clock_minute % 10) as i8,
                            0_i8,
                        ];
                        copy(
                            &raw mut text as *mut i8,
                            b"Time Of Day: \0" as *const u8 as *const i8,
                        );
                        append(&raw mut text as *mut i8, &raw mut clock as *mut i8);
                        if (*m).clock_adjusted != 0 {
                            let mut delta: i32 = ((*m).clock_hour - (*m).clock_base_hour + 24) % 24;
                            let mut n: [i8; 12] = [0; 12];
                            number(&raw mut n as *mut i8, delta);
                            append(&raw mut text as *mut i8, b" (+\0" as *const u8 as *const i8);
                            append(&raw mut text as *mut i8, &raw mut n as *mut i8);
                            append(&raw mut text as *mut i8, b")\0" as *const u8 as *const i8);
                        }
                    }
                    4 => {
                        copy(
                            &raw mut text as *mut i8,
                            b"Set Time Of Day\0" as *const u8 as *const i8,
                        );
                    }
                    _ => {}
                }
            } else if (*m).page == ISLES_ASSISTANCE as i32 {
                match row {
                    0 => {
                        copy(
                            &raw mut text as *mut i8,
                            b"+1 HP\0" as *const u8 as *const i8,
                        );
                        disabled = (*p).god_mode as i32;
                    }
                    1 => {
                        copy(
                            &raw mut text as *mut i8,
                            b"+1 Stamina\0" as *const u8 as *const i8,
                        );
                        disabled = (*p).god_mode as i32;
                    }
                    2 => {
                        copy(
                            &raw mut text as *mut i8,
                            b"+1 Silver\0" as *const u8 as *const i8,
                        );
                        disabled = (*p).god_mode as i32;
                    }
                    3 => {
                        copy(
                            &raw mut text as *mut i8,
                            b"Cleanse Ailments\0" as *const u8 as *const i8,
                        );
                    }
                    4 => {
                        if (*p).completed != 0 {
                            toggle(
                                &raw mut text as *mut i8,
                                b"God Mode: \0" as *const u8 as *const i8,
                                (*p).god_mode as i32,
                            );
                        } else {
                            copy(
                                &raw mut text as *mut i8,
                                b"God Mode: Locked (Complete Any Ending)\0" as *const u8
                                    as *const i8,
                            );
                        }
                        disabled = ((*p).completed == 0) as i32;
                    }
                    5 => {
                        copy(
                            &raw mut text as *mut i8,
                            b"Movement Speed Penalty: 50%, +1 Min (Max 15)\0" as *const u8
                                as *const i8,
                        );
                        disabled = 1;
                    }
                    _ => {}
                }
            } else if row == 0 {
                copy(
                    &raw mut text as *mut i8,
                    b"Enemy: \0" as *const u8 as *const i8,
                );
                append(&raw mut text as *mut i8, isles_enemy_name((*m).enemy_type));
            } else if row == 1 {
                copy(
                    &raw mut text as *mut i8,
                    b"Spawn Selected Enemy\0" as *const u8 as *const i8,
                );
                disabled = (isles_can_spawn(p, (*m).enemy_type) == 0) as i32;
            } else if row == 2 {
                copy(
                    &raw mut text as *mut i8,
                    if isles_can_spawn(p, (*m).enemy_type) != 0 {
                        b"Unlocked by a recorded defeat\0" as *const u8 as *const i8
                    } else {
                        b"Defeat this type first to unlock it\0" as *const u8 as *const i8
                    },
                );
                disabled = 1;
            }
            #[cfg(feature = "debug-tools")]
            if (*m).page == crate::debug_travel::PAGE && row < 8 {
                copy(text.as_mut_ptr(), crate::debug_travel::name(row));
                disabled = 0;
            }
            if text[0_usize] != 0 {
                paint.text.expect("non-null function pointer")(
                    paint.context,
                    isles_menu_row_x(m, row),
                    isles_menu_row_y(m, row),
                    &raw mut text as *mut i8,
                    (row == (*m).row) as i32,
                    disabled,
                );
            }
            if let Some(slider) = paint.slider.filter(|_| {
                (*m).page == ISLES_CONTROLS as i32 && (row == 2 || row == 4 || row == 5)
            }) {
                slider(
                    paint.context,
                    isles_menu_row_x(m, row) + 5,
                    isles_menu_row_y(m, row) + 15,
                    180,
                    if row == 2 {
                        (*p).settings.sensitivity_milli
                    } else if row == 4 {
                        (*p).settings.pitch_limit
                    } else {
                        (*p).settings.speed_milli
                    },
                    if row == 2 {
                        1
                    } else if row == 4 {
                        0
                    } else {
                        1000
                    },
                    if row == 2 {
                        2000
                    } else if row == 4 {
                        80
                    } else {
                        128000
                    },
                    (row == (*m).row) as i32,
                );
            }
        }
        row += 1;
    }
}
#[no_mangle]
/// # Safety
/// `p` must point to an initialized, aligned IslesProfile, valid for reading
/// throughout this call.
/// Writable arguments must not overlap other arguments or live references.
/// Painter callbacks must be valid for `paint.context`; background and text
/// callbacks must be present. Callbacks must not retain temporary text pointers
/// or mutate the input menu/profile while rendering.
pub unsafe extern "C" fn isles_hud_render(mut p: *const IslesProfile, mut paint: IslesPainter) {
    let mut timer: [i8; 6] = [0; 6];
    if isles_timer(p, &raw mut timer as *mut i8) == 0 {
        return;
    }
    paint.background.expect("non-null function pointer")(paint.context, 560, 244, 80, 34);
    paint.text.expect("non-null function pointer")(
        paint.context,
        580,
        253,
        &raw mut timer as *mut i8,
        0,
        0,
    );
}
