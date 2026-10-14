//! Native enemy placement with clear approach, floor and occupancy checks.
//! Initialize enemy state before its native action; ent_create may invoke the callback synchronously.
// Engine memory and patched instructions can be unaligned.
// All raw loads/stores preserve x86 unaligned access semantics.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct SpawnVec {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}
pub const ISLES_CATALOG_COUNT: i32 = 15;
static mut spawn_failure: i32 = 0;
static mut spawn_base: *mut i8 = ::core::ptr::null::<i8>() as *mut i8;
static mut spawn_busy: i32 = 0;
static mut pending_index: i32 = 0;
#[no_mangle]
/// # Safety
/// Call only on the game thread, without concurrent mutation of spawn state.
/// The returned static string must not be modified.
pub unsafe extern "C" fn isles_spawn_message() -> *const i8 {
    if spawn_failure == 1 {
        return b"Spawning unavailable while loading or sailing\0" as *const u8 as *const i8;
    }
    if spawn_failure == 2 {
        return b"Move to a clear approach before spawning\0" as *const u8 as *const i8;
    }
    if spawn_failure == 3 {
        return b"No walkable floor at the spawn location\0" as *const u8 as *const i8;
    }
    if spawn_failure == 4 {
        return b"Not enough room at the spawn location\0" as *const u8 as *const i8;
    }
    if spawn_failure == 5 {
        return b"Spawn location is occupied\0" as *const u8 as *const i8;
    }
    if spawn_failure == 7 {
        return b"Wait for the previous enemy to initialize\0" as *const u8 as *const i8;
    }
    if spawn_failure == 6 {
        return b"Could not create enemy\0" as *const u8 as *const i8;
    }
    b"Enemy spawned ahead\0" as *const u8 as *const i8
}
unsafe extern "C" fn trace_clear(mut base: *mut i8, mut a: SpawnVec, mut b: SpawnVec) -> i32 {
    let mut result: i32 = ::core::mem::transmute::<
        isize,
        Option<unsafe extern "C" fn(*mut SpawnVec, *mut SpawnVec, i32) -> i32>,
    >((base.offset(0x267b4_isize) as *mut i32).read_unaligned() as isize)
    .unwrap_unchecked()(
        &raw mut a,
        &raw mut b,
        ((1_u32 | 4_u32 | 8_u32 | 0x80000_u32 | 0x200000_u32) << 10) as i32,
    );
    (result <= 0) as i32
}
unsafe extern "C" fn spawn_action() {
    let mut base: *mut i8 = spawn_base;
    let mut entity: *mut i8 = ((base.offset(0x2825c_isize) as *mut *mut i32).read_unaligned()
        as *mut *mut i8)
        .read_unaligned();
    if entity.is_null() {
        spawn_busy = 0;
        return;
    }
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*(entity.offset(148_isize) as *mut i32)),
        13 * 1024,
    );
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*(entity.offset(152_isize) as *mut i32)),
        (pending_index + 1) * 1024,
    );
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*(entity.offset(148_isize).offset((19 * 4) as isize) as *mut i32)),
        0,
    );
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*(entity.offset(148_isize).offset((96 * 4) as isize) as *mut i32)),
        1024,
    );
    spawn_busy = 0;
    ::core::mem::transmute::<isize, Option<unsafe extern "C" fn() -> ()>>(
        (base.offset(0x7cc_isize) as *mut i32).read_unaligned() as isize,
    )
    .unwrap_unchecked()();
}
#[no_mangle]
/// # Safety
/// Call only on the game thread. `base` must address the supported, initialized
/// script image, with valid engine objects and function imports at its known offsets.
/// No Rust references may alias engine memory modified by this call or its callbacks.
pub unsafe extern "C" fn isles_spawn_native(mut base: *mut i8, mut index: i32) -> i32 {
    if spawn_busy != 0 {
        spawn_failure = 7;
        return 0;
    }
    spawn_failure = 1;
    if !(0..ISLES_CATALOG_COUNT).contains(&index)
        || (base.offset(0x27eac_isize) as *mut i32).read_unaligned() != 0
        || (base.offset(0x2868c_isize) as *mut i32).read_unaligned() != 0
    {
        return 0;
    }
    let mut player: *mut i8 =
        (base.offset(0x26c10_isize) as *mut *mut i32).read_unaligned() as *mut i8;
    if player.is_null() {
        return 0;
    }
    let mut start: SpawnVec = SpawnVec {
        x: (player.offset(16_isize) as *mut i32).read_unaligned(),
        y: (player.offset(20_isize) as *mut i32).read_unaligned(),
        z: (player.offset(24_isize) as *mut i32).read_unaligned() + 8192,
    };
    let mut delta: SpawnVec = SpawnVec {
        x: 48 * 1024,
        y: 0,
        z: 0,
    };
    let mut angle: SpawnVec = SpawnVec {
        x: (player.offset(28_isize) as *mut i32).read_unaligned(),
        y: 0,
        z: 0,
    };
    ::core::mem::transmute::<
        isize,
        Option<unsafe extern "C" fn(*mut SpawnVec, *mut SpawnVec) -> ()>,
    >((base.offset(0x2aea8_isize) as *mut i32).read_unaligned() as isize)
        .unwrap_unchecked()(&raw mut delta, &raw mut angle);
    let mut destination: SpawnVec = SpawnVec {
        x: ((start.x + delta.x) & !(16383)) + 8192,
        y: ((start.y + delta.y) & !(16383)) + 8192,
        z: start.z,
    };
    spawn_failure = 2;
    if trace_clear(base, start, destination) == 0 {
        return 0;
    }
    let mut floor_from: SpawnVec = destination;
    let mut floor_to: SpawnVec = destination;
    floor_from.z += 8192;
    floor_to.z -= 32768;
    let mut hit: i32 = ::core::mem::transmute::<
        isize,
        Option<unsafe extern "C" fn(*mut SpawnVec, *mut SpawnVec, i32) -> i32>,
    >((base.offset(0x267b4_isize) as *mut i32).read_unaligned() as isize)
    .unwrap_unchecked()(
        &raw mut floor_from,
        &raw mut floor_to,
        ((1_u32 | 4_u32 | 8_u32 | 0x80000_u32 | 0x200000_u32) << 10) as i32,
    );
    let mut contact: *mut i8 = ((base.offset(0x27368_isize) as *mut *mut i32).read_unaligned()
        as *mut *mut i8)
        .read_unaligned();
    let mut surface: *mut i8 = if !contact.is_null() {
        (contact.offset(84_isize) as *mut *mut i8).read_unaligned()
    } else {
        ::core::ptr::null_mut::<i8>()
    };
    spawn_failure = 3;
    if hit <= 0 || surface.is_null() {
        return 0;
    }
    let mut category: i32 = (surface.offset(148_isize) as *mut i32).read_unaligned();
    if category != 3072 && category != 5120 {
        return 0;
    }
    destination.z = (((base.offset(0x2a630_isize) as *mut *mut i32).read_unaligned()
        as *mut SpawnVec)
        .read_unaligned())
    .z + 1024;
    spawn_failure = 4;
    let mut height: i32 = 1024;
    while height <= 16384 {
        let mut middle: SpawnVec = destination;
        middle.z += height;
        let mut i: i32 = 0;
        while i < 8 {
            let mut edge: SpawnVec = middle;
            edge.x += if i < 2 {
                if i != 0 {
                    7168
                } else {
                    -(7168)
                }
            } else if i < 4 {
                0
            } else if i & 1 != 0 {
                7168
            } else {
                -(7168)
            };
            edge.y += if i < 2 {
                0
            } else if i < 4 {
                if i == 3 {
                    7168
                } else {
                    -(7168)
                }
            } else if i & 2 != 0 {
                7168
            } else {
                -(7168)
            };
            if trace_clear(base, middle, edge) == 0 {
                return 0;
            }
            i += 1;
        }
        height += 7168;
    }
    spawn_failure = 5;
    let mut other: *mut i8 = ::core::ptr::null_mut::<i8>();
    let mut visited: i32 = 0;
    loop {
        other = ::core::mem::transmute::<isize, Option<unsafe extern "C" fn(*mut i8) -> *mut i8>>(
            (base.offset(0x26c70_isize) as *mut i32).read_unaligned() as isize,
        )
        .unwrap_unchecked()(other);
        if other.is_null() {
            break;
        }
        visited += 1;
        if visited > 4096 {
            return 0;
        }
        let mut type_0: i32 = (other.offset(148_isize) as *mut i32).read_unaligned();
        if type_0 == 3072 || type_0 == 5120 || type_0 == 0 || type_0 == 1024 {
            continue;
        }
        let mut dx: i32 = (other.offset(16_isize) as *mut i32).read_unaligned() - destination.x;
        let mut dy: i32 = (other.offset(20_isize) as *mut i32).read_unaligned() - destination.y;
        let mut dz: i32 = (other.offset(24_isize) as *mut i32).read_unaligned() - destination.z;
        if dx > -(16384) && dx < 16384 && dy > -(16384) && dy < 16384 && dz > -(16384) && dz < 16384
        {
            return 0;
        }
    }
    spawn_failure = 6;
    spawn_base = base;
    pending_index = index;
    spawn_busy = 1;
    let mut entity: *mut i8 = ::core::mem::transmute::<
        isize,
        Option<unsafe extern "C" fn(*const i8, *mut SpawnVec, *mut ::core::ffi::c_void) -> *mut i8>,
    >(
        (base.offset(0x26c1c_isize) as *mut i32).read_unaligned() as isize
    )
    .unwrap_unchecked()(
        if index == 14 {
            b"squid_monster.mdl\0" as *const u8 as *const i8
        } else {
            b"monster.mdl\0" as *const u8 as *const i8
        },
        &raw mut destination,
        ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
            Some(spawn_action as unsafe extern "C" fn() -> ()),
        ),
    );
    if entity.is_null() {
        spawn_busy = 0;
        return 0;
    }
    spawn_failure = 0;
    1
}
