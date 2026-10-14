//! Apply native display, language and audio settings without restarting.
//! Sound volume zero means unchanged to the engine; positive fixed-point unit one produces silence.
// Engine memory and patched instructions can be unaligned.
// All raw loads/stores preserve x86 unaligned access semantics.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct OptionsVec {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}
static mut audio_ready: i32 = 0;
static mut last_game_volume: i32 = 0;
static mut last_music_volume: i32 = 0;
unsafe extern "C" fn tune(mut base: *mut i8, mut offset: i32, mut level: i32, mut gain: f32) {
    let mut handle: i32 = (base.offset(offset as isize) as *mut i32).read_unaligned();
    if handle == 0
        || ::core::mem::transmute::<isize, Option<unsafe extern "C" fn(i32) -> i32>>(
            (base.offset(0x2930c_isize) as *mut i32).read_unaligned() as isize,
        )
        .unwrap_unchecked()(handle)
            == 0
    {
        return;
    }
    let mut volume: i32 = (level as f32 * gain) as i32;
    volume = volume.clamp(1, 100 * 1024);
    ::core::mem::transmute::<isize, Option<unsafe extern "C" fn(i32, i32, i32, i32) -> i32>>(
        (base.offset(0x293c8_isize) as *mut i32).read_unaligned() as isize,
    )
    .unwrap_unchecked()(handle, volume, 0, 0);
}
#[no_mangle]
/// # Safety
/// Call only on the game thread. `base` must address the supported, initialized
/// script image, with valid engine objects and function imports at its known offsets.
/// No Rust references may alias engine memory modified by this call or its callbacks.
pub unsafe extern "C" fn isles_options_audio(mut base: *mut i8) {
    if (base.offset(0x2930c_isize) as *mut i32).read_unaligned() == 0
        || (base.offset(0x293c8_isize) as *mut i32).read_unaligned() == 0
    {
        return;
    }
    let mut game: f32 = (base.offset(0x27f30_isize) as *mut f32).read_unaligned();
    let mut music: f32 = (base.offset(0x28258_isize) as *mut f32).read_unaligned();
    if audio_ready == 0
        || last_music_volume != (base.offset(0x28258_isize) as *mut i32).read_unaligned()
    {
        tune(
            base,
            0x28228,
            (base.offset(0x28254_isize) as *mut i32).read_unaligned(),
            music,
        );
        last_music_volume = (base.offset(0x28258_isize) as *mut i32).read_unaligned();
    }
    if audio_ready == 0
        || last_game_volume != (base.offset(0x27f30_isize) as *mut i32).read_unaligned()
    {
        tune(base, 0x265a4, 50 * 1024, game);
        tune(
            base,
            0x268b8,
            (base.offset(0x268bc_isize) as *mut i32).read_unaligned(),
            game,
        );
        tune(
            base,
            0x26668,
            (base.offset(0x2666c_isize) as *mut i32).read_unaligned(),
            game,
        );
        tune(
            base,
            0x27f60,
            100 * 1024
                - ((base.offset(0x27f64_isize) as *mut i32).read_unaligned() as f32 / 1.2f32)
                    as i32,
            game,
        );
        tune(
            base,
            0x2afa8,
            100 * 1024
                - ((base.offset(0x2afac_isize) as *mut i32).read_unaligned() as f32 / 1.2f32)
                    as i32,
            game,
        );
        tune(
            base,
            0x282d0,
            100 * 1024
                - ((base.offset(0x282d4_isize) as *mut i32).read_unaligned() as f32 / 1.2f32)
                    as i32,
            game,
        );
        tune(
            base,
            0x28f08,
            (if (base.offset(0x273e4_isize) as *mut i32).read_unaligned() != 0 {
                25
            } else {
                100
            }) * 1024,
            game,
        );
        last_game_volume = (base.offset(0x27f30_isize) as *mut i32).read_unaligned();
    }
    audio_ready = 1;
}
#[no_mangle]
/// # Safety
/// Call only on the game thread. `base` must address the supported, initialized
/// script image, with valid engine objects and function imports at its known offsets.
/// No Rust references may alias engine memory modified by this call or its callbacks.
pub unsafe extern "C" fn isles_options_labels(mut base: *mut i8) {
    static mut labels: [[u16; 32]; 2] = unsafe {
        [
            ::core::mem::transmute::<
                [u8; 64],
                [u16; 32],
            >(
                *b"S\0a\0v\0e\0 \0A\0n\0d\0 \0A\0p\0p\0l\0y\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            ::core::mem::transmute::<
                [u8; 64],
                [u16; 32],
            >(
                *b"S\0p\0e\0i\0c\0h\0e\0r\0n\0 \0u\0n\0d\0 \0A\0n\0w\0e\0n\0d\0e\0n\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        ]
    };
    static mut changed: [[u16; 64]; 2] = unsafe {
        [
            ::core::mem::transmute::<
                [u8; 128],
                [u16; 64],
            >(
                *b"O\0p\0t\0i\0o\0n\0s\0 \0C\0h\0a\0n\0g\0e\0d\0 \0-\0 \0U\0s\0e\0 \0S\0a\0v\0e\0 \0A\0n\0d\0 \0A\0p\0p\0l\0y\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            ::core::mem::transmute::<
                [u8; 128],
                [u16; 64],
            >(
                *b"G\0e\0a\0e\0n\0d\0e\0r\0t\0 \0-\0 \0S\0p\0e\0i\0c\0h\0e\0r\0n\0 \0u\0n\0d\0 \0A\0n\0w\0e\0n\0d\0e\0n\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        ]
    };
    static mut saved: [[u16; 48]; 2] = unsafe {
        [
            ::core::mem::transmute::<
                [u8; 96],
                [u16; 48],
            >(
                *b"O\0p\0t\0i\0o\0n\0s\0 \0S\0a\0v\0e\0d\0 \0A\0n\0d\0 \0A\0p\0p\0l\0i\0e\0d\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            ::core::mem::transmute::<
                [u8; 96],
                [u16; 48],
            >(
                *b"O\0p\0t\0i\0o\0n\0e\0n\0 \0G\0e\0s\0p\0e\0i\0c\0h\0e\0r\0t\0 \0U\0n\0d\0 \0A\0n\0g\0e\0w\0e\0n\0d\0e\0t\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        ]
    };
    let mut german: i32 =
        ((base.offset(0x27e70_isize) as *mut i32).read_unaligned() == 2048) as i32;
    if (base.offset(0x29564_isize) as *mut i32).read_unaligned() == 0 {
        return;
    }
    if (base.offset(0x29c0c_isize) as *mut i32).read_unaligned() != 0 {
        ::core::mem::transmute::<
            isize,
            Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, *const u16) -> ()>,
        >((base.offset(0x29564_isize) as *mut i32).read_unaligned() as isize)
        .unwrap_unchecked()(
            (base.offset(0x29c0c_isize) as *mut i32).read_unaligned() as *mut ::core::ffi::c_void,
            &raw const *(&raw const labels as *const [u16; 32]).offset(german as isize)
                as *const u16,
        );
    }
    let mut i: i32 = 0;
    while i < 6 {
        let mut target: *mut ::core::ffi::c_void =
            (base.offset((0x2a3c8 + 4 * i) as isize) as *mut i32).read_unaligned()
                as *mut ::core::ffi::c_void;
        if !target.is_null() {
            ::core::mem::transmute::<
                isize,
                Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, *const u16) -> ()>,
            >((base.offset(0x29564_isize) as *mut i32).read_unaligned() as isize)
            .unwrap_unchecked()(
                target,
                if i != 0 {
                    &raw const *(&raw const changed as *const [u16; 64]).offset(german as isize)
                        as *const u16
                } else {
                    &raw const *(&raw const saved as *const [u16; 48]).offset(german as isize)
                        as *const u16
                },
            );
        }
        i += 1;
    }
}
#[no_mangle]
/// # Safety
/// Call only on the game thread. `base` must address the supported, initialized
/// script image, with valid engine objects and function imports at its known offsets.
/// No Rust references may alias engine memory modified by this call or its callbacks.
pub unsafe extern "C" fn isles_options_apply(mut base: *mut i8) {
    isles_options_audio(base);
    let mut desktop_w: i32 =
        ::core::mem::transmute::<isize, Option<unsafe extern "C" fn(i32) -> i32>>(
            (base.offset(0x2a5f0_isize) as *mut i32).read_unaligned() as isize,
        )
        .unwrap_unchecked()(0);
    let mut desktop_h: i32 =
        ::core::mem::transmute::<isize, Option<unsafe extern "C" fn(i32) -> i32>>(
            (base.offset(0x2a5f0_isize) as *mut i32).read_unaligned() as isize,
        )
        .unwrap_unchecked()(1024);
    let mut size: OptionsVec = OptionsVec { x: 0, y: 0, z: 0 };
    let mut position: OptionsVec = OptionsVec { x: 0, y: 0, z: 0 };
    let mut style: i32 = 0;
    if (base.offset(0x2adb0_isize) as *mut i32).read_unaligned() == 1024 {
        position = OptionsVec {
            x: -(1024),
            y: -(1024),
            z: 0,
        };
        size = OptionsVec {
            x: desktop_w + 1024,
            y: desktop_h + 1024,
            z: 0,
        };
        style = 1024;
    } else {
        size = OptionsVec {
            x: (base.offset(0x2ae44_isize) as *mut i32).read_unaligned() + 6 * 1024,
            y: (base.offset(0x2ae3c_isize) as *mut i32).read_unaligned() + 29 * 1024,
            z: 0,
        };
        position = OptionsVec {
            x: (desktop_w - size.x) / 2,
            y: (desktop_h - size.y) / 2,
            z: 0,
        };
        style = 240 * 1024;
    }
    ::core::mem::transmute::<
        isize,
        Option<
            unsafe extern "C" fn(
                *mut OptionsVec,
                *mut OptionsVec,
                i32,
                *mut ::core::ffi::c_void,
            ) -> i32,
        >,
    >((base.offset(0x2af0c_isize) as *mut i32).read_unaligned() as isize)
    .unwrap_unchecked()(
        &raw mut position,
        &raw mut size,
        style,
        (base.offset(0x29eac_isize) as *mut i32).read_unaligned() as *mut ::core::ffi::c_void,
    );
    if (base.offset(0x27ed4_isize) as *mut i32).read_unaligned() != 0 {
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!(
                *((*(base.offset(0x27ed4_isize) as *mut i32) + 32) as *mut i32)
            ),
            (base.offset(0x2ae20_isize) as *mut i32).read_unaligned(),
        );
    }
    static mut readers: [i32; 6] = [0x408, 0x414, 0x378, 0x37c, 0x40c, 0x460];
    let mut i: u32 = 0_u32;
    while (i as usize)
        < (::core::mem::size_of::<[i32; 6]>() as usize)
            .wrapping_div(::core::mem::size_of::<i32>() as usize)
    {
        ::core::mem::transmute::<isize, Option<unsafe extern "C" fn() -> ()>>(
            (base.offset(readers[i as usize] as isize) as *mut i32).read_unaligned() as isize,
        )
        .unwrap_unchecked()();
        i = i.wrapping_add(1);
    }
    isles_options_labels(base);
    ::core::mem::transmute::<isize, Option<unsafe extern "C" fn() -> ()>>(
        (base.offset(0x714_isize) as *mut i32).read_unaligned() as isize,
    )
    .unwrap_unchecked()();
}
