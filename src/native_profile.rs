//! Save-bound profile persistence through resolved Win32 stdcall imports.
//! Native Save.txt is read-only. Commit the 84-byte sidecar with temporary-file replacement.
use crate::types::*;
// Engine memory and patched instructions can be unaligned.
// All raw loads/stores preserve x86 unaligned access semantics.
extern "C" {
    fn isles_defaults(p: *mut IslesProfile, id_lo: IslesU32, id_hi: IslesU32);
    fn isles_encode(p: *const IslesProfile, out: *mut u8) -> i32;
    fn isles_decode(
        p: *mut IslesProfile,
        in_0: *const u8,
        size: u32,
        expected_lo: IslesU32,
        expected_hi: IslesU32,
    ) -> i32;
}

pub type U = u32;
unsafe extern "C" fn path_for(
    mut base: *mut i8,
    mut slot: i32,
    mut out: *mut i8,
    mut name: *const i8,
) -> i32 {
    if !(1..=5).contains(&slot) {
        return 0;
    }
    let mut directory: *mut U = (base.offset(0x29014_isize) as *mut U).read_unaligned() as *mut U;
    if directory.is_null() || (directory).read_unaligned() == 0 {
        return 0;
    }
    let mut root: *const i8 =
        (((directory).read_unaligned()).wrapping_add(12 as U) as *mut *const i8).read_unaligned();
    if root.is_null() {
        return 0;
    }
    let mut n: u32 = 0_u32;
    while (root.offset(n as isize)).read_unaligned() as i32 != 0 && n < 200_u32 {
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(*out.offset(n as isize)),
            (root.offset(n as isize)).read_unaligned(),
        );
        n = n.wrapping_add(1);
    }
    if n == 200_u32 {
        return 0;
    }
    let mut tail: *const i8 = b"\\Save_\0" as *const u8 as *const i8;
    while (tail).read_unaligned() != 0 {
        let fresh0 = tail;
        tail = tail.offset(1);
        let fresh1 = n;
        n = n.wrapping_add(1);
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(*out.offset(fresh1 as isize)),
            (fresh0).read_unaligned(),
        );
    }
    let fresh2 = n;
    n = n.wrapping_add(1);
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*out.offset(fresh2 as isize)),
        ('0' as i32 + slot) as i8,
    );
    let fresh3 = n;
    n = n.wrapping_add(1);
    core::ptr::write_unaligned(
        core::ptr::addr_of_mut!(*out.offset(fresh3 as isize)),
        '\\' as i8,
    );
    while (name).read_unaligned() != 0 {
        let fresh4 = name;
        name = name.offset(1);
        let fresh5 = n;
        n = n.wrapping_add(1);
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(*out.offset(fresh5 as isize)),
            (fresh4).read_unaligned(),
        );
    }
    core::ptr::write_unaligned(core::ptr::addr_of_mut!(*out.offset(n as isize)), 0_i8);
    1
}
unsafe extern "C" fn open_read(mut base: *mut i8, mut path: *const i8) -> U {
    ::core::mem::transmute::<
        isize,
        Option<unsafe extern "stdcall" fn(*const i8, U, U, *mut ::core::ffi::c_void, U, U, U) -> U>,
    >((base.offset(0x2555c_isize) as *mut U).read_unaligned() as isize)
    .unwrap_unchecked()(
        path,
        0x80000000 as U,
        1 as U,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
        3 as U,
        0 as U,
        0 as U,
    )
}
unsafe extern "C" fn close_file(mut base: *mut i8, mut file: U) {
    ::core::mem::transmute::<isize, Option<unsafe extern "stdcall" fn(U) -> i32>>(
        (base.offset(0x25490_isize) as *mut U).read_unaligned() as isize,
    )
    .unwrap_unchecked()(file);
}
unsafe extern "C" fn identity(
    mut base: *mut i8,
    mut slot: i32,
    mut lo: *mut U,
    mut hi: *mut U,
) -> i32 {
    let mut path: [i8; 256] = [0; 256];
    if path_for(
        base,
        slot,
        &raw mut path as *mut i8,
        b"Save.txt\0" as *const u8 as *const i8,
    ) == 0
    {
        return 0;
    }
    let mut f: U = open_read(base, &raw mut path as *mut i8);
    if f == !0_u32 {
        return 0;
    }
    let mut size: U = ::core::mem::transmute::<
        isize,
        Option<unsafe extern "stdcall" fn(U, *mut ::core::ffi::c_void) -> U>,
    >((base.offset(0x25a04_isize) as *mut U).read_unaligned() as isize)
    .unwrap_unchecked()(f, ::core::ptr::null_mut::<::core::ffi::c_void>());
    let mut a: U = 2166136261 as U;
    let mut b: U = 5381 as U;
    if size == 0 || size > (2 * 1024 * 1024) as U {
        close_file(base, f);
        return 0;
    }
    let mut buffer: [u8; 256] = [0; 256];
    let mut left: U = size;
    while left != 0 {
        let mut n: U = if left < 256 as U { left } else { 256 as U };
        let mut got: U = 0 as U;
        if ::core::mem::transmute::<
            isize,
            Option<
                unsafe extern "stdcall" fn(
                    U,
                    *mut ::core::ffi::c_void,
                    U,
                    *mut U,
                    *mut ::core::ffi::c_void,
                ) -> i32,
            >,
        >((base.offset(0x26068_isize) as *mut U).read_unaligned() as isize)
        .unwrap_unchecked()(
            f,
            &raw mut buffer as *mut u8 as *mut ::core::ffi::c_void,
            n,
            &raw mut got,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
        ) == 0
            || got != n
        {
            close_file(base, f);
            return 0;
        }
        let mut i: U = 0 as U;
        while i < n {
            a = (a as u32 ^ buffer[i as usize] as u32).wrapping_mul(16777619_u32) as U;
            b = ((b as u32).wrapping_mul(33_u32) ^ buffer[i as usize] as u32) as U;
            i = i.wrapping_add(1);
        }
        left = left.wrapping_sub(n);
    }
    close_file(base, f);
    core::ptr::write_unaligned(core::ptr::addr_of_mut!(*lo), a);
    core::ptr::write_unaligned(core::ptr::addr_of_mut!(*hi), b ^ size);
    (a != 0 || b ^ size != 0) as i32
}
#[no_mangle]
/// # Safety
/// Call only on the game thread. `base` must address the supported, initialized
/// script image, with valid engine objects and function imports at its known offsets.
/// No Rust references may alias engine memory modified by this call or its callbacks.
/// `p` must point to an initialized, aligned, writable profile disjoint from
/// engine memory and any overlapping live references.
pub unsafe extern "C" fn isles_profile_load(
    mut base: *mut i8,
    mut slot: i32,
    mut p: *mut IslesProfile,
) -> i32 {
    let mut lo: U = 0;
    let mut hi: U = 0;
    if identity(base, slot, &raw mut lo, &raw mut hi) == 0 {
        return 0;
    }
    isles_defaults(p, lo as IslesU32, hi as IslesU32);
    let mut path: [i8; 256] = [0; 256];
    if path_for(
        base,
        slot,
        &raw mut path as *mut i8,
        b"Isles.dat\0" as *const u8 as *const i8,
    ) == 0
    {
        return 0;
    }
    let mut f: U = open_read(base, &raw mut path as *mut i8);
    if f == !0_u32 {
        return 1;
    }
    let mut data: [u8; 84] = [0; 84];
    let mut size: U = ::core::mem::transmute::<
        isize,
        Option<unsafe extern "stdcall" fn(U, *mut ::core::ffi::c_void) -> U>,
    >((base.offset(0x25a04_isize) as *mut U).read_unaligned() as isize)
    .unwrap_unchecked()(f, ::core::ptr::null_mut::<::core::ffi::c_void>());
    let mut got: U = 0 as U;
    let mut ok: i32 = (size as usize == ::core::mem::size_of::<[u8; 84]>() as usize
        && ::core::mem::transmute::<
            isize,
            Option<
                unsafe extern "stdcall" fn(
                    U,
                    *mut ::core::ffi::c_void,
                    U,
                    *mut U,
                    *mut ::core::ffi::c_void,
                ) -> i32,
            >,
        >((base.offset(0x26068_isize) as *mut U).read_unaligned() as isize)
        .unwrap_unchecked()(
            f,
            &raw mut data as *mut u8 as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<[u8; 84]>() as U,
            &raw mut got,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
        ) != 0) as i32;
    close_file(base, f);
    if ok != 0 && got as usize == ::core::mem::size_of::<[u8; 84]>() as usize {
        isles_decode(
            p,
            &raw mut data as *mut u8,
            ::core::mem::size_of::<[u8; 84]>() as u32,
            lo as IslesU32,
            hi as IslesU32,
        );
    }
    1
}
#[no_mangle]
/// # Safety
/// Call only on the game thread. `base` must address the supported, initialized
/// script image, with valid engine objects and function imports at its known offsets.
/// No Rust references may alias engine memory modified by this call or its callbacks.
/// `p` must point to an initialized, aligned, writable profile disjoint from
/// engine memory and any overlapping live references.
pub unsafe extern "C" fn isles_profile_save(
    mut base: *mut i8,
    mut slot: i32,
    mut p: *mut IslesProfile,
    mut rebind: i32,
) -> i32 {
    let mut lo: U = 0;
    let mut hi: U = 0;
    if identity(base, slot, &raw mut lo, &raw mut hi) == 0 {
        return 0;
    }
    if rebind == 0
        && (lo != ((p).read_unaligned()).profile_id_lo
            || hi != ((p).read_unaligned()).profile_id_hi)
    {
        return 0;
    }
    let mut next: IslesProfile = (p).read_unaligned();
    next.profile_id_lo = lo as IslesU32;
    next.profile_id_hi = hi as IslesU32;
    let mut data: [u8; 84] = [0; 84];
    if isles_encode(&raw mut next, &raw mut data as *mut u8) == 0 {
        return 0;
    }
    let mut temp: [i8; 256] = [0; 256];
    let mut dest: [i8; 256] = [0; 256];
    if path_for(
        base,
        slot,
        &raw mut temp as *mut i8,
        b"Isles.tmp\0" as *const u8 as *const i8,
    ) == 0
        || path_for(
            base,
            slot,
            &raw mut dest as *mut i8,
            b"Isles.dat\0" as *const u8 as *const i8,
        ) == 0
    {
        return 0;
    }
    let mut f: U = ::core::mem::transmute::<
        isize,
        Option<unsafe extern "stdcall" fn(*const i8, U, U, *mut ::core::ffi::c_void, U, U, U) -> U>,
    >((base.offset(0x2555c_isize) as *mut U).read_unaligned() as isize)
    .unwrap_unchecked()(
        &raw mut temp as *mut i8,
        0x40000000 as U,
        0 as U,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
        2 as U,
        0 as U,
        0 as U,
    );
    if f == !0_u32 {
        return 0;
    }
    let mut got: U = 0 as U;
    let mut ok: i32 = ::core::mem::transmute::<
        isize,
        Option<
            unsafe extern "stdcall" fn(
                U,
                *const ::core::ffi::c_void,
                U,
                *mut U,
                *mut ::core::ffi::c_void,
            ) -> i32,
        >,
    >((base.offset(0x26528_isize) as *mut U).read_unaligned() as isize)
    .unwrap_unchecked()(
        f,
        &raw mut data as *mut u8 as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[u8; 84]>() as U,
        &raw mut got,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    );
    close_file(base, f);
    if ok == 0
        || got as usize != ::core::mem::size_of::<[u8; 84]>() as usize
        || ::core::mem::transmute::<
            isize,
            Option<unsafe extern "stdcall" fn(*const i8, *const i8, U) -> i32>,
        >((base.offset(0x25f30_isize) as *mut U).read_unaligned() as isize)
        .unwrap_unchecked()(&raw mut temp as *mut i8, &raw mut dest as *mut i8, 9 as U)
            == 0
    {
        ::core::mem::transmute::<isize, Option<unsafe extern "stdcall" fn(*const i8) -> i32>>(
            (base.offset(0x25658_isize) as *mut U).read_unaligned() as isize,
        )
        .unwrap_unchecked()(&raw mut temp as *mut i8);
        return 0;
    }
    core::ptr::write_unaligned(core::ptr::addr_of_mut!(*p), next);
    1
}
