// Rust port of the verified 1.3.4 adapter. Engine calls run on the game thread.
pub const ISLES_CATALOG_COUNT: i32 = 15;
static NAMES: &[u8] = b"Spider\0Scorpion\0Ghoul\0Snake\0Automaton\0Roc\0Manticore\0Orek\0Necromancer\0Ancient One\0Rat\0Cave Spider\0Albino Spider\0Serpent Man\0Squid\0";
const NAME_OFFSETS: [u8; 15] = [0, 7, 16, 22, 28, 38, 42, 52, 57, 69, 81, 85, 97, 111, 123];
#[no_mangle]
/// # Safety
/// The returned pointer refers to static catalog storage and must not be used to
/// mutate that storage.
pub unsafe extern "C" fn isles_enemy_name(mut index: i32) -> *const i8 {
    if (0..ISLES_CATALOG_COUNT).contains(&index) {
        NAMES
            .as_ptr()
            .add(NAME_OFFSETS[index as usize] as usize)
            .cast()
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
