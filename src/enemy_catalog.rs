// Rust port of the verified 1.3.4 adapter. Engine calls run on the game thread.
pub const ISLES_CATALOG_COUNT: i32 = 15;
static mut names: [[i8; 18]; 15] = unsafe {
    [
        ::core::mem::transmute::<[u8; 18], [i8; 18]>(*b"Spider\0\0\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 18], [i8; 18]>(*b"Scorpion\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 18], [i8; 18]>(*b"Ghoul\0\0\0\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 18], [i8; 18]>(*b"Snake\0\0\0\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 18], [i8; 18]>(*b"Automaton\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 18], [i8; 18]>(*b"Roc\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 18], [i8; 18]>(*b"Manticore\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 18], [i8; 18]>(*b"Orek\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 18], [i8; 18]>(*b"Necromancer\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 18], [i8; 18]>(*b"Ancient One\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 18], [i8; 18]>(*b"Rat\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 18], [i8; 18]>(*b"Cave Spider\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 18], [i8; 18]>(*b"Albino Spider\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 18], [i8; 18]>(*b"Serpent Man\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<[u8; 18], [i8; 18]>(*b"Squid\0\0\0\0\0\0\0\0\0\0\0\0\0"),
    ]
};
#[no_mangle]
/// # Safety
/// The returned pointer refers to static catalog storage and must not be used to
/// mutate that storage.
pub unsafe extern "C" fn isles_enemy_name(mut index: i32) -> *const i8 {
    if (0..ISLES_CATALOG_COUNT).contains(&index) {
        &raw const *(&raw const names as *const [i8; 18]).offset(index as isize) as *const i8
    } else {
        b"Unknown\0" as *const u8 as *const i8
    }
}
#[no_mangle]
pub extern "C" fn isles_enemy_index(mut category: i32, mut species: i32) -> i32 {
    if category == 13 && (1..=15).contains(&species) {
        species - 1
    } else {
        -(1)
    }
}
