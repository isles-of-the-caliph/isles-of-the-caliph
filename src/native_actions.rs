//! Native fixed-point boosts, ailment repair and time-of-day controls.
//! Cache-only ailment repair is free; an actual boost or cleanse adds the bounded movement penalty.
use crate::types::*;
// Engine memory and patched instructions can be unaligned.
// All raw loads/stores preserve x86 unaligned access semantics.
extern "C" {
    fn isles_valid(p: *const IslesProfile) -> i32;
}

pub const ISLES_SILVER: IslesBoost = 2;
pub const ISLES_STAMINA: IslesBoost = 1;
pub const ISLES_HP: IslesBoost = 0;

pub const ISLES_PENALTY_STEP: u32 = 60000_u32;
pub const ISLES_PENALTY_MAX: u32 = 900000_u32;
#[no_mangle]
/// # Safety
/// `p` must point to an initialized, aligned, writable profile and `value` to
/// a writable i32. Neither may overlap the other or live references during the call.
pub unsafe extern "C" fn isles_boost_native(
    mut p: *mut IslesProfile,
    mut value: *mut i32,
    mut maximum: i32,
    mut kind: IslesBoost,
    mut alive: i32,
) -> i32 {
    if alive == 0
        || isles_valid(p) == 0
        || ((p).read_unaligned()).god_mode != 0
        || !(ISLES_HP..=ISLES_SILVER).contains(&kind)
    {
        return 0;
    }
    let mut limit: i32 = if kind == ISLES_SILVER {
        2147483647
    } else {
        maximum
    };
    if (value).read_unaligned() < 0 || (value).read_unaligned() >= limit {
        return 0;
    }
    let mut increment: i32 = if limit - (value).read_unaligned() < 1024 {
        limit - (value).read_unaligned()
    } else {
        1024
    };
    if kind == ISLES_SILVER && increment != 1024 {
        return 0;
    }
    {
        let address = core::ptr::addr_of_mut!(*value);
        core::ptr::write_unaligned(address, (address).read_unaligned() + increment);
    };
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!((*p).penalty_ms),
        (if ((p).read_unaligned()).penalty_ms > ISLES_PENALTY_MAX.wrapping_sub(ISLES_PENALTY_STEP) {
            ISLES_PENALTY_MAX
        } else {
            ((p).read_unaligned())
                .penalty_ms
                .wrapping_add(ISLES_PENALTY_STEP)
        }) as IslesU32,
    );
    1
}
#[no_mangle]
/// # Safety
/// Call only on the game thread. `base` must address the supported, initialized
/// script image, with valid engine objects and function imports at its known offsets.
/// No Rust references may alias engine memory modified by this call or its callbacks.
/// `p` must point to an initialized, aligned, writable profile disjoint from
/// engine memory and any overlapping live references.
pub unsafe extern "C" fn isles_cleanse_native(mut p: *mut IslesProfile, mut base: *mut i8) -> i32 {
    if isles_valid(p) == 0 || (base.offset(0x28680_isize) as *mut i32).read_unaligned() <= 0 {
        return 0;
    }
    static mut ailments: [i32; 6] = [0x28694, 0x28678, 0x28684, 0x286a4, 0x269c4, 0x269b8];
    let mut changed: i32 = 0;
    let mut i: u32 = 0_u32;
    while (i as usize)
        < (::core::mem::size_of::<[i32; 6]>() as usize)
            .wrapping_div(::core::mem::size_of::<i32>() as usize)
    {
        if (base.offset(ailments[i as usize] as isize) as *mut i32).read_unaligned() != 0 {
            changed = 1;
        }
        i = i.wrapping_add(1);
    }
    if (base.offset(0x27ff0_isize) as *mut i32).read_unaligned() < 102400
        || (base.offset(0x2869c_isize) as *mut i32).read_unaligned() < 102400
    {
        changed = 1;
    }
    static mut caches: [i32; 9] = [
        0x269a4, 0x269a8, 0x269ac, 0x26994, 0x26998, 0x2699c, 0x269a0, 0x286b8, 0x26a9c,
    ];
    let mut repaired: i32 = 0;
    let mut i_0: u32 = 0_u32;
    while (i_0 as usize)
        < (::core::mem::size_of::<[i32; 9]>() as usize)
            .wrapping_div(::core::mem::size_of::<i32>() as usize)
    {
        let mut value: *mut i32 = base.offset(caches[i_0 as usize] as isize) as *mut i32;
        if (value).read_unaligned() != 0 {
            repaired = 1;
        }
        core::ptr::write_unaligned(core::ptr::addr_of_mut!(*value), 0);
        i_0 = i_0.wrapping_add(1);
    }
    static mut derived: [i32; 4] = [0x286bc, 0x26aa0, 0x29430, 0x29428];
    let mut i_1: u32 = 0_u32;
    while i_1 < 4_u32 {
        let mut value_0: *mut i32 = base.offset(derived[i_1 as usize] as isize) as *mut i32;
        let mut expected: i32 = if i_1 == 3_u32 { 1536 } else { 59 * 1024 };
        if (value_0).read_unaligned() != expected {
            repaired = 1;
        }
        core::ptr::write_unaligned(core::ptr::addr_of_mut!(*value_0), expected);
        i_1 = i_1.wrapping_add(1);
    }
    if changed == 0 {
        return if repaired != 0 { 2 } else { 0 };
    }
    let mut i_2: u32 = 0_u32;
    while (i_2 as usize)
        < (::core::mem::size_of::<[i32; 6]>() as usize)
            .wrapping_div(::core::mem::size_of::<i32>() as usize)
    {
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(*(base.offset(ailments[i_2 as usize] as isize) as *mut i32)),
            0,
        );
        i_2 = i_2.wrapping_add(1);
    }
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*(base.offset(0x27ff0_isize) as *mut i32)),
        102400,
    );
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*(base.offset(0x2869c_isize) as *mut i32)),
        102400,
    );
    if ((p).read_unaligned()).god_mode == 0 {
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*p).penalty_ms),
            (if ((p).read_unaligned()).penalty_ms
                > ISLES_PENALTY_MAX.wrapping_sub(ISLES_PENALTY_STEP)
            {
                ISLES_PENALTY_MAX
            } else {
                ((p).read_unaligned())
                    .penalty_ms
                    .wrapping_add(ISLES_PENALTY_STEP)
            }) as IslesU32,
        );
    }
    1
}
#[no_mangle]
pub extern "C" fn isles_clock_minutes(mut height: i32, mut direction: i32) -> i32 {
    height = height.clamp(-(204800), 204800);
    let mut phase: i32 = if direction > 0 {
        height + 204800
    } else {
        204800 - height
    };
    let mut minutes: i32 = (phase * 18 + 5120) / 10240;
    if minutes >= 720 {
        minutes = 719;
    }
    minutes + (if direction > 0 { 0 } else { 720 })
}
#[no_mangle]
/// # Safety
/// `height` and `direction` must point to separate writable i32 storage,
/// without concurrent access or overlapping live references.
pub unsafe extern "C" fn isles_clock_phase_minutes(
    mut minutes: i32,
    mut height: *mut i32,
    mut direction: *mut i32,
) -> i32 {
    if !(0..1440).contains(&minutes) {
        return 0;
    }
    let mut phase: i32 = minutes % 720 * 10240 / 18;
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*direction),
        if minutes < 720 { 1024 } else { -(1024) },
    );
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*height),
        if minutes < 720 {
            phase - 204800
        } else {
            204800 - phase
        },
    );
    if (height).read_unaligned() <= -(204800) {
        core::ptr::write_unaligned(core::ptr::addr_of_mut!(*height), -(204799));
    }
    if (height).read_unaligned() >= 204800 {
        core::ptr::write_unaligned(core::ptr::addr_of_mut!(*height), 204799);
    }
    1
}
#[no_mangle]
/// # Safety
/// `height` and `direction` must point to separate writable i32 storage,
/// without concurrent access or overlapping live references.
pub unsafe extern "C" fn isles_clock_phase(
    mut hour: i32,
    mut height: *mut i32,
    mut direction: *mut i32,
) -> i32 {
    ((0..24).contains(&hour) && isles_clock_phase_minutes(hour * 60, height, direction) != 0) as i32
}
