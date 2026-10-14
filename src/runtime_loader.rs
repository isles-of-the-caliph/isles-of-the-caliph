//! Size-limited loader and fallback dispatch.
//! Validate the module hash/header, relocate while writable, then seal code RX before publication.
// Engine memory and patched instructions can be unaligned.
// All raw loads/stores preserve x86 unaligned access semantics.
pub type U = u32;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct Loader {
    pub magic: U,
    pub module: U,
    pub error: U,
    pub calls: U,
    pub menu_open: U,
    pub flags: U,
    pub pitch_limit: U,
}
#[no_mangle]
/// # Safety
/// Call only on the game thread. `base` must address the supported, initialized
/// script image, with valid engine objects and function imports at its known offsets.
/// No Rust references may alias engine memory modified by this call or its callbacks.
/// `frame` must be the writable saved-register frame for the corresponding
/// assembly hook; null is allowed only for entry paths that do not access it.
pub unsafe extern "C" fn extension_tick(mut base: *mut i8, mut frame: *mut i8) {
    let mut s: *mut Loader = base.offset(0x1966c0_isize).offset(-0x45_isize) as *mut Loader;
    if ((s).read_unaligned()).magic != 0x49534c32 as U {
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).magic), 0x49534c32 as U);
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).module), 0 as U);
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).error), 0 as U);
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).calls), 0 as U);
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).menu_open), 0 as U);
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).flags), 127 as U);
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).pitch_limit), 80 as U);
        let mut path: [i8; 10] = [0; 10];
        ::core::ptr::write_volatile(&mut path[0_usize] as *mut i8, 'i' as i8);
        ::core::ptr::write_volatile(&mut path[1_usize] as *mut i8, 's' as i8);
        ::core::ptr::write_volatile(&mut path[2_usize] as *mut i8, 'l' as i8);
        ::core::ptr::write_volatile(&mut path[3_usize] as *mut i8, 'e' as i8);
        ::core::ptr::write_volatile(&mut path[4_usize] as *mut i8, 's' as i8);
        ::core::ptr::write_volatile(&mut path[5_usize] as *mut i8, '.' as i8);
        ::core::ptr::write_volatile(&mut path[6_usize] as *mut i8, 'b' as i8);
        ::core::ptr::write_volatile(&mut path[7_usize] as *mut i8, 'i' as i8);
        ::core::ptr::write_volatile(&mut path[8_usize] as *mut i8, 'n' as i8);
        ::core::ptr::write_volatile(&mut path[9_usize] as *mut i8, 0_i8);
        let mut file: U = ::core::mem::transmute::<
            isize,
            Option<
                unsafe extern "stdcall" fn(*mut i8, U, U, *mut ::core::ffi::c_void, U, U, U) -> U,
            >,
        >(
            (base.offset(0x2555c_isize) as *mut U).read_unaligned() as isize
        )
        .unwrap_unchecked()(
            &raw mut path as *mut i8,
            0x80000000 as U,
            1 as U,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            3 as U,
            0 as U,
            0 as U,
        );
        if file == !0_u32 {
            core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).error), 1 as U);
            return;
        }
        let mut size: U =
            ::core::mem::transmute::<
                isize,
                Option<unsafe extern "stdcall" fn(U, *mut ::core::ffi::c_void) -> U>,
            >((base.offset(0x25a04_isize) as *mut U).read_unaligned() as isize)
            .unwrap_unchecked()(file, ::core::ptr::null_mut::<::core::ffi::c_void>());
        let mut got: U = 0 as U;
        let mut data: *mut u8 = ::core::ptr::null_mut::<u8>();
        if size >= 32 as U && size <= 49152 as U {
            data = ::core::mem::transmute::<
                isize,
                Option<
                    unsafe extern "stdcall" fn(
                        *mut ::core::ffi::c_void,
                        U,
                        U,
                        U,
                    ) -> *mut ::core::ffi::c_void,
                >,
            >((base.offset(0x264c0_isize) as *mut U).read_unaligned() as isize)
            .unwrap_unchecked()(
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                65536 as U,
                0x3000 as U,
                4 as U,
            ) as *mut u8;
        }
        if data.is_null() {
            ::core::mem::transmute::<isize, Option<unsafe extern "stdcall" fn(U) -> i32>>(
                (base.offset(0x25490_isize) as *mut U).read_unaligned() as isize,
            )
            .unwrap_unchecked()(file);
            core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).error), 2 as U);
            return;
        }
        let mut ok: i32 =
            ::core::mem::transmute::<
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
                file,
                data as *mut ::core::ffi::c_void,
                size,
                &raw mut got,
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
            );
        ::core::mem::transmute::<isize, Option<unsafe extern "stdcall" fn(U) -> i32>>(
            (base.offset(0x25490_isize) as *mut U).read_unaligned() as isize,
        )
        .unwrap_unchecked()(file);
        let mut header: *mut U = data as *mut U;
        let mut hash: U = 2166136261 as U;
        let mut i: U = 0 as U;
        while i < size {
            if i < 16 as U || i >= 20 as U {
                hash = (hash as u32 ^ (data.offset(i as isize)).read_unaligned() as u32)
                    .wrapping_mul(16777619_u32) as U;
            }
            i = i.wrapping_add(1);
        }
        if ok == 0
            || got != size
            || (header.offset(0_isize)).read_unaligned() != 0x49534c32 as U
            || (header.offset(1_isize)).read_unaligned() != 2 as U
            || (header.offset(2_isize)).read_unaligned() != size
            || (header.offset(3_isize)).read_unaligned() < 32 as U
            || (header.offset(3_isize)).read_unaligned() >= size
            || (header.offset(4_isize)).read_unaligned() != hash
        {
            ::core::mem::transmute::<
                isize,
                Option<unsafe extern "stdcall" fn(*mut ::core::ffi::c_void, U, U) -> i32>,
            >((base.offset(0x264c8_isize) as *mut U).read_unaligned() as isize)
            .unwrap_unchecked()(data as *mut ::core::ffi::c_void, 0 as U, 0x8000 as U);
            core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).error), 3 as U);
            return;
        }
        if (header.offset(3_isize)).read_unaligned() < 64 as U
            || (header.offset(5_isize)).read_unaligned() < 64 as U
            || (header.offset(5_isize)).read_unaligned() >= size
            || (header.offset(6_isize)).read_unaligned() < 64 as U
            || (header.offset(6_isize)).read_unaligned() >= size
            || (header.offset(11_isize)).read_unaligned() < 64 as U
            || (header.offset(11_isize)).read_unaligned() >= size
        {
            ::core::mem::transmute::<
                isize,
                Option<unsafe extern "stdcall" fn(*mut ::core::ffi::c_void, U, U) -> i32>,
            >((base.offset(0x264c8_isize) as *mut U).read_unaligned() as isize)
            .unwrap_unchecked()(data as *mut ::core::ffi::c_void, 0 as U, 0x8000 as U);
            core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).error), 3 as U);
            return;
        }
        let mut initial: U = 0 as U;
        if ::core::mem::transmute::<
            isize,
            Option<unsafe extern "stdcall" fn(*mut ::core::ffi::c_void, U, U, *mut U) -> i32>,
        >((base.offset(0x264d4_isize) as *mut U).read_unaligned() as isize)
        .unwrap_unchecked()(
            data as *mut ::core::ffi::c_void,
            49152 as U,
            0x40 as U,
            &raw mut initial,
        ) == 0
            || ::core::mem::transmute::<
                *mut u8,
                Option<unsafe extern "C" fn(*mut i8, *mut u8, U) -> i32>,
            >(data.offset((header.offset(6_isize)).read_unaligned() as isize))
            .unwrap_unchecked()(base, data, size)
                == 0
        {
            ::core::mem::transmute::<
                isize,
                Option<unsafe extern "stdcall" fn(*mut ::core::ffi::c_void, U, U) -> i32>,
            >((base.offset(0x264c8_isize) as *mut U).read_unaligned() as isize)
            .unwrap_unchecked()(data as *mut ::core::ffi::c_void, 0 as U, 0x8000 as U);
            core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).error), 5 as U);
            return;
        }
        let mut previous: U = 0 as U;
        if ::core::mem::transmute::<
            isize,
            Option<unsafe extern "stdcall" fn(*mut ::core::ffi::c_void, U, U, *mut U) -> i32>,
        >((base.offset(0x264d4_isize) as *mut U).read_unaligned() as isize)
        .unwrap_unchecked()(
            data as *mut ::core::ffi::c_void,
            49152 as U,
            0x20 as U,
            &raw mut previous,
        ) == 0
        {
            ::core::mem::transmute::<
                isize,
                Option<unsafe extern "stdcall" fn(*mut ::core::ffi::c_void, U, U) -> i32>,
            >((base.offset(0x264c8_isize) as *mut U).read_unaligned() as isize)
            .unwrap_unchecked()(data as *mut ::core::ffi::c_void, 0 as U, 0x8000 as U);
            core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).error), 4 as U);
            return;
        }
        ::core::mem::transmute::<
            isize,
            Option<unsafe extern "stdcall" fn(U, *mut ::core::ffi::c_void, U) -> i32>,
        >((base.offset(0x25850_isize) as *mut U).read_unaligned() as isize)
        .unwrap_unchecked()(!(0 as U), data as *mut ::core::ffi::c_void, size);
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*s).module), data as U);
    }
    if ((s).read_unaligned()).module != 0 {
        let mut h: *mut U = ((s).read_unaligned()).module as *mut U;
        ::core::mem::transmute::<isize, Option<unsafe extern "C" fn(*mut i8, *mut i8) -> ()>>(
            ((s).read_unaligned())
                .module
                .wrapping_add((h.offset(3_isize)).read_unaligned()) as isize,
        )
        .unwrap_unchecked()(base, frame);
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*s).calls),
            ((s).read_unaligned()).calls.wrapping_add(1),
        );
    }
}
#[no_mangle]
/// # Safety
/// Call only on the game thread. `base` must address the supported, initialized
/// script image, with valid engine objects and function imports at its known offsets.
/// No Rust references may alias engine memory modified by this call or its callbacks.
pub unsafe extern "C" fn runtime_rebind(
    mut base: *mut i8,
    mut original: i32,
    mut kind: i32,
) -> i32 {
    let mut s: *mut Loader = base.offset(0x1966c0_isize).offset(-0x45_isize) as *mut Loader;
    if ((s).read_unaligned()).magic == 0x49534c32 as U && ((s).read_unaligned()).module != 0 {
        let mut h: *mut U = ((s).read_unaligned()).module as *mut U;
        return ::core::mem::transmute::<
            isize,
            Option<unsafe extern "C" fn(*mut i8, i32, i32) -> i32>,
        >(
            ((s).read_unaligned())
                .module
                .wrapping_add((h.offset(5_isize)).read_unaligned()) as isize,
        )
        .unwrap_unchecked()(base, original, kind);
    }
    ::core::mem::transmute::<*mut i8, Option<unsafe extern "C" fn(*mut i8, i32, i32) -> i32>>(
        base.offset(0x195662_isize).offset(-0x45_isize),
    )
    .unwrap_unchecked()(base, original, kind)
}
#[no_mangle]
/// # Safety
/// Call only on the game thread. `base` must address the supported, initialized
/// script image, with valid engine objects and function imports at its known offsets.
/// No Rust references may alias engine memory modified by this call or its callbacks.
/// `frame` must be the writable saved-register frame for the corresponding
/// assembly hook; null is allowed only for entry paths that do not access it.
pub unsafe extern "C" fn runtime_event(mut base: *mut i8, mut frame: *mut i8, mut event: i32) {
    let mut s: *mut Loader = base.offset(0x1966c0_isize).offset(-0x45_isize) as *mut Loader;
    if ((s).read_unaligned()).magic == 0x49534c32 as U && ((s).read_unaligned()).module != 0 {
        let mut h: *mut U = ((s).read_unaligned()).module as *mut U;
        ::core::mem::transmute::<isize, Option<unsafe extern "C" fn(*mut i8, *mut i8, i32) -> ()>>(
            ((s).read_unaligned())
                .module
                .wrapping_add((h.offset(11_isize)).read_unaligned()) as isize,
        )
        .unwrap_unchecked()(base, frame, event);
    } else {
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(*(base.offset((0x1966c0 - 0x45 + 32) as isize,) as *mut U)),
            event as U,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(*(base.offset((0x1966c0 - 0x45 + 36) as isize,) as *mut U)),
            (frame as *mut U).read_unaligned(),
        );
    };
}
#[no_mangle]
/// # Safety
/// Call only on the game thread. `base` must address the supported, initialized
/// script image, with valid engine objects and function imports at its known offsets.
/// No Rust references may alias engine memory modified by this call or its callbacks.
pub unsafe extern "C" fn runtime_options(mut base: *mut i8, mut event: i32) {
    let mut s: *mut Loader = base.offset(0x1966c0_isize).offset(-0x45_isize) as *mut Loader;
    if ((s).read_unaligned()).magic != 0x49534c32 as U {
        extension_tick(base, ::core::ptr::null_mut::<i8>());
    }
    if ((s).read_unaligned()).module != 0 {
        let mut h: *mut U = ((s).read_unaligned()).module as *mut U;
        ::core::mem::transmute::<isize, Option<unsafe extern "C" fn(*mut i8, *mut i8, i32) -> ()>>(
            ((s).read_unaligned())
                .module
                .wrapping_add((h.offset(11_isize)).read_unaligned()) as isize,
        )
        .unwrap_unchecked()(base, ::core::ptr::null_mut::<i8>(), event);
    } else if event == 8 {
        ::core::mem::transmute::<*mut i8, Option<unsafe extern "C" fn() -> ()>>(
            base.offset(0x23e8cb_isize).offset(-0x45_isize),
        )
        .unwrap_unchecked()();
    }
}
