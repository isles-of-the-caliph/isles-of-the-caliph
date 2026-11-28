//! Run the mod's platform-independent gameplay and save code on each installer host.
// Mirror the runtime crate's lint settings for its generated C ABI adapters.
#![allow(dead_code, unused_mut, unused_assignments, unused_parens)]

#[path = "../../src/mod_rules.rs"]
mod mod_rules;
#[path = "../../src/profile_codec.rs"]
mod profile_codec;
#[path = "../../src/types.rs"]
mod types;

use std::mem::MaybeUninit;
use types::IslesProfile;

#[test]
fn enemy_unlock_is_portable_and_belongs_to_one_character() {
    let mut storage = MaybeUninit::<IslesProfile>::uninit();
    let mut save = [0u8; profile_codec::ISLES_PROFILE_BYTES as usize];
    // The mod initializes the entire profile. Its codec reads/writes the fixed
    // save buffer and publishes a decoded profile only on success.
    unsafe {
        mod_rules::isles_defaults(storage.as_mut_ptr(), 1, 2);
        let mut player = storage.assume_init();
        mod_rules::isles_defeat(&mut player, 31, 1);
        assert_eq!(profile_codec::isles_encode(&player, save.as_mut_ptr()), 1);
        assert_eq!(&save[..4], b"ISLS");
        assert_eq!(&save[40..44], &0x8000_0000u32.to_le_bytes());

        let mut destination = MaybeUninit::<IslesProfile>::uninit();
        let size = save.len() as u32;
        assert_eq!(
            profile_codec::isles_decode(destination.as_mut_ptr(), save.as_ptr(), size, 1, 3),
            0
        );
        assert_eq!(
            profile_codec::isles_decode(destination.as_mut_ptr(), save.as_ptr(), size, 1, 2),
            1
        );
        let restored = destination.assume_init();
        assert_eq!(mod_rules::isles_can_spawn(&restored, 31), 1);
        assert_eq!(mod_rules::isles_can_spawn(&restored, 30), 0);
    }
}
