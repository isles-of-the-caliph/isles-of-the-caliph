use crate::types::*;
// Rust port of the verified 1.3.4 adapter. Engine calls run on the game thread.
extern "C" {
    fn isles_defaults(p: *mut IslesProfile, id_lo: IslesU32, id_hi: IslesU32);
    fn isles_valid(p: *const IslesProfile) -> i32;
}

pub const ISLES_MINIMAP_BELOW: IslesFeature = 64;
pub const ISLES_LIGHTING: IslesFeature = 32;
pub const ISLES_FLIGHT: IslesFeature = 16;
pub const ISLES_CURSOR_CAPTURE: IslesFeature = 8;
pub const ISLES_MENU_MOUSE: IslesFeature = 4;
pub const ISLES_MOUSE_LOOK: IslesFeature = 2;
pub const ISLES_FREE_MOVEMENT: IslesFeature = 1;

pub const ISLES_SCHEMA: i32 = 2;
pub const ISLES_PROFILE_BYTES: i32 = 84;
unsafe extern "C" fn put(mut p: *mut u8, mut v: IslesU32) {
    let mut i: i32 = 0;
    while i < 4 {
        *p.offset(i as isize) = (v >> (8 * i)) as u8;
        i += 1;
    }
}
unsafe extern "C" fn get(mut p: *const u8) -> IslesU32 {
    let mut v: IslesU32 = 0 as IslesU32;
    let mut i: i32 = 0;
    while i < 4 {
        v |= (*p.offset(i as isize) as IslesU32) << (8 * i);
        i += 1;
    }
    v
}
unsafe extern "C" fn checksum(mut p: *const u8, mut n: u32) -> IslesU32 {
    let mut h: IslesU32 = 2166136261 as IslesU32;
    loop {
        let fresh0 = n;
        n = n.wrapping_sub(1);
        if !(fresh0 != 0) {
            break;
        }
        let fresh1 = p;
        p = p.offset(1);
        h = (h as u32 ^ *fresh1 as u32).wrapping_mul(16777619_u32) as IslesU32;
    }
    h
}
#[no_mangle]
/// # Safety
/// `p` must point to an initialized, aligned profile. `out` must have
/// ISLES_PROFILE_BYTES writable bytes and must not overlap `p`.
pub unsafe extern "C" fn isles_encode(mut p: *const IslesProfile, mut out: *mut u8) -> i32 {
    if isles_valid(p) == 0 {
        return 0;
    }
    let mut i: u32 = 0_u32;
    while i < ISLES_PROFILE_BYTES as u32 {
        *out.offset(i as isize) = 0_u8;
        i = i.wrapping_add(1);
    }
    put(out, 0x534c5349 as IslesU32);
    put(out.offset(4_isize), (*p).schema);
    put(out.offset(8_isize), ISLES_PROFILE_BYTES as IslesU32);
    put(out.offset(12_isize), (*p).profile_id_lo);
    put(out.offset(16_isize), (*p).profile_id_hi);
    put(out.offset(20_isize), (*p).settings.features);
    put(
        out.offset(24_isize),
        (*p).settings.sensitivity_milli as IslesU32,
    );
    put(out.offset(28_isize), (*p).settings.speed_milli as IslesU32);
    put(out.offset(32_isize), (*p).settings.invert_y as IslesU32);
    put(out.offset(36_isize), (*p).settings.pitch_limit as IslesU32);
    let mut i_0: i32 = 0;
    while i_0 < 4 {
        put(
            out.offset(40_isize).offset((i_0 * 4) as isize),
            (*p).defeated[i_0 as usize],
        );
        i_0 += 1;
    }
    put(out.offset(56_isize), (*p).completed);
    put(out.offset(60_isize), (*p).god_mode);
    put(out.offset(64_isize), (*p).penalty_ms);
    put(out.offset(68_isize), (*p).settings.flight_key as IslesU32);
    put(out.offset(72_isize), (*p).settings.lighting_key as IslesU32);
    put(out.offset(80_isize), checksum(out as *const u8, 80_u32));
    1
}
#[no_mangle]
/// # Safety
/// When `size` equals ISLES_PROFILE_BYTES, `in_0` must have that many readable
/// bytes. `p` must point to aligned, writable profile storage disjoint from the input.
pub unsafe extern "C" fn isles_decode(
    mut p: *mut IslesProfile,
    mut in_0: *const u8,
    mut size: u32,
    mut lo: IslesU32,
    mut hi: IslesU32,
) -> i32 {
    if size != ISLES_PROFILE_BYTES as u32
        || get(in_0) != 0x534c5349 as IslesU32
        || get(in_0.offset(4_isize)) != 1 as IslesU32
            && get(in_0.offset(4_isize)) != ISLES_SCHEMA as IslesU32
        || get(in_0.offset(8_isize)) != ISLES_PROFILE_BYTES as IslesU32
        || get(in_0.offset(12_isize)) != lo
        || get(in_0.offset(16_isize)) != hi
        || get(in_0.offset(80_isize)) != checksum(in_0, 80_u32)
    {
        return 0;
    }
    let mut i: i32 = if get(in_0.offset(4_isize)) == 1 as IslesU32 {
        68
    } else {
        76
    };
    while i < 80 {
        if *in_0.offset(i as isize) != 0 {
            return 0;
        }
        i += 1;
    }
    let mut candidate: IslesProfile = IslesProfile {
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
    isles_defaults(&raw mut candidate, lo, hi);
    candidate.settings.features = get(in_0.offset(20_isize))
        | ISLES_FLIGHT as i32 as IslesU32
        | ISLES_LIGHTING as i32 as IslesU32;
    candidate.settings.features &= !(ISLES_MOUSE_LOOK as i32) as IslesU32;
    if candidate.settings.features & ISLES_FREE_MOVEMENT as i32 as IslesU32 != 0 {
        candidate.settings.features |= ISLES_MOUSE_LOOK as i32 as IslesU32;
    }
    candidate.settings.sensitivity_milli = get(in_0.offset(24_isize)) as i32;
    candidate.settings.speed_milli = get(in_0.offset(28_isize)) as i32;
    candidate.settings.invert_y = get(in_0.offset(32_isize)) as i32;
    candidate.settings.pitch_limit = get(in_0.offset(36_isize)) as i32;
    let mut i_0: i32 = 0;
    while i_0 < 4 {
        candidate.defeated[i_0 as usize] = get(in_0.offset(40_isize).offset((i_0 * 4) as isize));
        i_0 += 1;
    }
    candidate.completed = get(in_0.offset(56_isize));
    candidate.god_mode = get(in_0.offset(60_isize));
    candidate.penalty_ms = get(in_0.offset(64_isize));
    if get(in_0.offset(4_isize)) == 2 as IslesU32 {
        candidate.settings.flight_key = get(in_0.offset(68_isize)) as i32;
        candidate.settings.lighting_key = get(in_0.offset(72_isize)) as i32;
    }
    if isles_valid(&raw mut candidate) == 0 {
        return 0;
    }
    *p = candidate;
    1
}
