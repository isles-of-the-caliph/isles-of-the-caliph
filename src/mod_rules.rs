use crate::types::*;
// Rust port of the verified 1.3.4 adapter. Engine calls run on the game thread.

pub const ISLES_SILVER: IslesBoost = 2;
pub const ISLES_STAMINA: IslesBoost = 1;
pub const ISLES_HP: IslesBoost = 0;

pub const ISLES_SCHEMA: i32 = 2;
pub const ISLES_ENEMY_TYPES: i32 = 128;
pub const ISLES_PENALTY_STEP: u32 = 60000_u32;
pub const ISLES_PENALTY_MAX: u32 = 900000_u32;
pub const ISLES_DEFAULT_FEATURES: u32 = 127_u32;
// Fixed flora is opt-in (bit 128), independent of default features.
const ISLES_ALLOWED_FEATURES: u32 = ISLES_DEFAULT_FEATURES | 128;
pub const ISLES_SHORTCUT_COUNT: i32 = 55;
#[no_mangle]
/// # Safety
/// `p` must point to aligned, writable storage for an IslesProfile, with no
/// overlapping live references during initialization.
pub unsafe extern "C" fn isles_defaults(
    mut p: *mut IslesProfile,
    mut lo: IslesU32,
    mut hi: IslesU32,
) {
    let mut b: *mut u8 = p as *mut u8;
    let mut i: u32 = 0_u32;
    while (i as usize) < ::core::mem::size_of::<IslesProfile>() as usize {
        *b.offset(i as isize) = 0_u8;
        i = i.wrapping_add(1);
    }
    (*p).schema = ISLES_SCHEMA as IslesU32;
    (*p).profile_id_lo = lo;
    (*p).profile_id_hi = hi;
    (*p).settings.features = ISLES_DEFAULT_FEATURES as IslesU32;
    (*p).settings.sensitivity_milli = 180;
    (*p).settings.speed_milli = 32000;
    (*p).settings.pitch_limit = 80;
    (*p).settings.flight_key = 0;
    (*p).settings.lighting_key = 1;
}
#[no_mangle]
/// # Safety
/// `p` must point to an initialized, aligned IslesProfile, valid for reading
/// throughout this call.
/// Writable arguments must not overlap other arguments or live references.
pub unsafe extern "C" fn isles_valid(mut p: *const IslesProfile) -> i32 {
    ((*p).schema == ISLES_SCHEMA as IslesU32
        && ((*p).profile_id_lo != 0 || (*p).profile_id_hi != 0)
        && (*p).settings.features & !ISLES_ALLOWED_FEATURES == 0
        && (*p).settings.sensitivity_milli >= 1
        && (*p).settings.sensitivity_milli <= 2000
        && (*p).settings.speed_milli >= 1000
        && (*p).settings.speed_milli <= 128000
        && ((*p).settings.invert_y == 0 || (*p).settings.invert_y == 1)
        && (*p).settings.pitch_limit >= 0
        && (*p).settings.pitch_limit <= 80
        && (*p).settings.flight_key >= 0
        && (*p).settings.flight_key < ISLES_SHORTCUT_COUNT
        && (*p).settings.lighting_key >= 0
        && (*p).settings.lighting_key < ISLES_SHORTCUT_COUNT
        && (*p).settings.flight_key != (*p).settings.lighting_key
        && (*p).completed <= 1 as IslesU32
        && (*p).god_mode <= 1 as IslesU32
        && ((*p).god_mode == 0 || (*p).completed != 0)
        && (*p).penalty_ms <= ISLES_PENALTY_MAX
        && ((*p).god_mode == 0 || (*p).penalty_ms == 0)) as i32
}
#[no_mangle]
pub extern "C" fn isles_active(mut a: IslesActivity) -> i32 {
    (a.loaded != 0
        && a.alive != 0
        && a.focused != 0
        && a.menu == 0
        && a.loading == 0
        && a.dialogue == 0) as i32
}
#[no_mangle]
/// # Safety
/// `p` must point to an initialized, aligned IslesProfile, valid for exclusive writing
/// throughout this call.
/// Writable arguments must not overlap other arguments or live references.
pub unsafe extern "C" fn isles_tick(
    mut p: *mut IslesProfile,
    mut elapsed: IslesU32,
    mut a: IslesActivity,
) {
    if (*p).god_mode != 0 && (*p).completed != 0 {
        (*p).penalty_ms = 0 as IslesU32;
        return;
    }
    if isles_active(a) == 0 {
        return;
    }
    (*p).penalty_ms = if elapsed >= (*p).penalty_ms {
        0 as IslesU32
    } else {
        (*p).penalty_ms.wrapping_sub(elapsed)
    };
}
#[no_mangle]
/// # Safety
/// `p` must point to an initialized, aligned IslesProfile, valid for exclusive writing
/// throughout this call.
/// `r` must point to an initialized, aligned IslesResources, valid for exclusive writing
/// throughout this call.
/// Writable arguments must not overlap other arguments or live references.
pub unsafe extern "C" fn isles_boost(
    mut p: *mut IslesProfile,
    mut r: *mut IslesResources,
    mut kind: IslesBoost,
) -> i32 {
    if isles_valid(p) == 0 || (*r).health <= 0 || (*p).god_mode != 0 && (*p).completed != 0 {
        return 0;
    }
    if kind == ISLES_HP {
        if (*r).health >= (*r).max_health {
            return 0;
        }
        (*r).health += 1;
    } else if kind == ISLES_STAMINA {
        if (*r).stamina >= (*r).max_stamina {
            return 0;
        }
        (*r).stamina += 1;
    } else if kind == ISLES_SILVER {
        if (*r).silver < 0 || (*r).silver >= 2097151 {
            return 0;
        }
        (*r).silver += 1;
    } else {
        return 0;
    }
    (*p).penalty_ms = (if (*p).penalty_ms > ISLES_PENALTY_MAX.wrapping_sub(ISLES_PENALTY_STEP) {
        ISLES_PENALTY_MAX
    } else {
        (*p).penalty_ms.wrapping_add(ISLES_PENALTY_STEP)
    }) as IslesU32;
    1
}
#[no_mangle]
/// # Safety
/// `p` must point to an initialized, aligned IslesProfile, valid for exclusive writing
/// throughout this call.
/// Writable arguments must not overlap other arguments or live references.
pub unsafe extern "C" fn isles_set_god(mut p: *mut IslesProfile, mut enabled: i32) -> i32 {
    if enabled != 0 && (*p).completed == 0 {
        return 0;
    }
    (*p).god_mode = (enabled != 0) as i32 as IslesU32;
    if enabled != 0 {
        (*p).penalty_ms = 0 as IslesU32;
    }
    1
}
#[no_mangle]
/// # Safety
/// `p` must point to an initialized, aligned IslesProfile, valid for exclusive writing
/// throughout this call.
/// Writable arguments must not overlap other arguments or live references.
pub unsafe extern "C" fn isles_complete(mut p: *mut IslesProfile) {
    (*p).completed = 1 as IslesU32;
}
#[no_mangle]
/// # Safety
/// `p` must point to an initialized, aligned IslesProfile, valid for exclusive writing
/// throughout this call.
/// Writable arguments must not overlap other arguments or live references.
pub unsafe extern "C" fn isles_defeat(mut p: *mut IslesProfile, mut type_0: i32, mut credit: i32) {
    if credit != 0 && (0..ISLES_ENEMY_TYPES).contains(&type_0) {
        (*p).defeated[(type_0 as u32).wrapping_div(32_u32) as usize] |=
            1_u32 << (type_0 as u32).wrapping_rem(32_u32);
    }
}
#[no_mangle]
/// # Safety
/// `p` must point to an initialized, aligned IslesProfile, valid for reading
/// throughout this call.
/// Writable arguments must not overlap other arguments or live references.
pub unsafe extern "C" fn isles_can_spawn(mut p: *const IslesProfile, mut type_0: i32) -> i32 {
    ((0..ISLES_ENEMY_TYPES).contains(&type_0)
        && (*p).defeated[(type_0 as u32).wrapping_div(32_u32) as usize]
            & 1_u32 << (type_0 as u32).wrapping_rem(32_u32)
            != 0) as i32
}
#[no_mangle]
/// # Safety
/// `p` must point to an initialized, aligned IslesProfile, valid for reading
/// throughout this call.
/// Writable arguments must not overlap other arguments or live references.
pub unsafe extern "C" fn isles_penalized(mut p: *const IslesProfile) -> i32 {
    ((*p).penalty_ms != 0 && !((*p).god_mode != 0 && (*p).completed != 0)) as i32
}
#[no_mangle]
/// # Safety
/// `p` must point to an initialized, aligned IslesProfile, valid for reading
/// throughout this call.
/// Writable arguments must not overlap other arguments or live references.
pub unsafe extern "C" fn isles_speed(mut p: *const IslesProfile) -> i32 {
    (*p).settings.speed_milli / (if isles_penalized(p) != 0 { 2 } else { 1 })
}
#[no_mangle]
/// # Safety
/// `p` must point to an initialized, aligned profile. `out` must point to
/// at least six writable bytes, disjoint from `p` and any live references.
pub unsafe extern "C" fn isles_timer(mut p: *const IslesProfile, mut out: *mut i8) -> i32 {
    if isles_penalized(p) == 0 {
        *out.offset(0_isize) = 0_i8;
        return 0;
    }
    let mut secs: u32 = (*p).penalty_ms.wrapping_add(999_u32).wrapping_div(1000_u32);
    let mut minutes: u32 = secs.wrapping_div(60_u32);
    secs = secs.wrapping_rem(60_u32);
    *out.offset(0_isize) = ('0' as u32).wrapping_add(minutes.wrapping_div(10_u32)) as i8;
    *out.offset(1_isize) = ('0' as u32).wrapping_add(minutes.wrapping_rem(10_u32)) as i8;
    *out.offset(2_isize) = ':' as i8;
    *out.offset(3_isize) = ('0' as u32).wrapping_add(secs.wrapping_div(10_u32)) as i8;
    *out.offset(4_isize) = ('0' as u32).wrapping_add(secs.wrapping_rem(10_u32)) as i8;
    *out.offset(5_isize) = 0_i8;
    1
}
#[no_mangle]
/// # Safety
/// `p` must point to an initialized, aligned IslesProfile, valid for reading
/// throughout this call.
/// Writable arguments must not overlap other arguments or live references.
pub unsafe extern "C" fn isles_can_spend(
    mut p: *const IslesProfile,
    mut available: i32,
    mut amount: i32,
) -> i32 {
    (amount >= 0 && ((*p).god_mode != 0 && (*p).completed != 0 || available >= amount)) as i32
}
#[no_mangle]
/// # Safety
/// `p` must point to an initialized, aligned IslesProfile, valid for reading
/// throughout this call.
/// Writable arguments must not overlap other arguments or live references.
pub unsafe extern "C" fn isles_spend(
    mut p: *const IslesProfile,
    mut available: i32,
    mut amount: i32,
) -> i32 {
    if isles_can_spend(p, available, amount) == 0 {
        return available;
    }
    if (*p).god_mode != 0 && (*p).completed != 0 {
        available
    } else {
        available - amount
    }
}
#[no_mangle]
/// # Safety
/// `p` must point to an initialized, aligned IslesProfile, valid for reading
/// throughout this call.
/// Writable arguments must not overlap other arguments or live references.
pub unsafe extern "C" fn isles_damage(
    mut p: *const IslesProfile,
    mut health: i32,
    mut amount: i32,
) -> i32 {
    if amount <= 0 || (*p).god_mode != 0 && (*p).completed != 0 {
        return health;
    }
    if amount >= health {
        0
    } else {
        health - amount
    }
}
