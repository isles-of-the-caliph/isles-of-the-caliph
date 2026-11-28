//! Stable shortcut IDs in Isles.dat. Append entries; never reorder them.
//! Compact engine offsets and packed labels are runtime-only, not save data.
#[derive(Copy, Clone)]
// Internal table only: omit padding between the compact key and label offsets.
#[repr(C, packed)]
pub struct Shortcut {
    offset_low: u16,
    name_offset: u8,
}
impl Shortcut {
    pub fn offset(self) -> i32 {
        0x20000 + self.offset_low as i32
    }
    pub fn name(self) -> *const i8 {
        unsafe { NAMES.as_ptr().add(self.name_offset as usize).cast() }
    }
}
static NAMES: &[u8] = b"=\x00-\x00B\x00C\x00F\x00G\x00H\x00I\x00J\x00K\x00L\x00M\x00N\x00O\x00P\x00T\x00U\x00V\x00X\x00Y\x00Z\x000\x001\x002\x003\x004\x005\x006\x007\x008\x009\x00F1\x00F2\x00F3\x00F4\x00F5\x00F7\x00F9\x00F10\x00F11\x00F12\x00[\x00]\x00,\x00.\x00/\x00;\x00'\x00Backslash\x00`\x00Home\x00End\x00Insert\x00Delete\x00Backspace\x00";
pub static isles_shortcuts: [Shortcut; 55] = [
    Shortcut {
        offset_low: 0x7d3c,
        name_offset: 0,
    }, // =
    Shortcut {
        offset_low: 0x7db4,
        name_offset: 2,
    }, // -
    Shortcut {
        offset_low: 0x7cd4,
        name_offset: 4,
    }, // B
    Shortcut {
        offset_low: 0x7cf0,
        name_offset: 6,
    }, // C
    Shortcut {
        offset_low: 0x7d44,
        name_offset: 8,
    }, // F
    Shortcut {
        offset_low: 0x7d80,
        name_offset: 10,
    }, // G
    Shortcut {
        offset_low: 0x7d8c,
        name_offset: 12,
    }, // H
    Shortcut {
        offset_low: 0x7d94,
        name_offset: 14,
    }, // I
    Shortcut {
        offset_low: 0x7da0,
        name_offset: 16,
    }, // J
    Shortcut {
        offset_low: 0x7da4,
        name_offset: 18,
    }, // K
    Shortcut {
        offset_low: 0x7da8,
        name_offset: 20,
    }, // L
    Shortcut {
        offset_low: 0x7db0,
        name_offset: 22,
    }, // M
    Shortcut {
        offset_low: 0x7db8,
        name_offset: 24,
    }, // N
    Shortcut {
        offset_low: 0x7dbc,
        name_offset: 26,
    }, // O
    Shortcut {
        offset_low: 0x7dc8,
        name_offset: 28,
    }, // P
    Shortcut {
        offset_low: 0x7e30,
        name_offset: 30,
    }, // T
    Shortcut {
        offset_low: 0x7e44,
        name_offset: 32,
    }, // U
    Shortcut {
        offset_low: 0x7e4c,
        name_offset: 34,
    }, // V
    Shortcut {
        offset_low: 0x7e54,
        name_offset: 36,
    }, // X
    Shortcut {
        offset_low: 0x7e58,
        name_offset: 38,
    }, // Y
    Shortcut {
        offset_low: 0x7e5c,
        name_offset: 40,
    }, // Z
    Shortcut {
        offset_low: 0x7c90,
        name_offset: 42,
    }, // 0
    Shortcut {
        offset_low: 0x7c94,
        name_offset: 44,
    }, // 1
    Shortcut {
        offset_low: 0x7c98,
        name_offset: 46,
    }, // 2
    Shortcut {
        offset_low: 0x7c9c,
        name_offset: 48,
    }, // 3
    Shortcut {
        offset_low: 0x7ca0,
        name_offset: 50,
    }, // 4
    Shortcut {
        offset_low: 0x7ca4,
        name_offset: 52,
    }, // 5
    Shortcut {
        offset_low: 0x7ca8,
        name_offset: 54,
    }, // 6
    Shortcut {
        offset_low: 0x7cac,
        name_offset: 56,
    }, // 7
    Shortcut {
        offset_low: 0x7cb0,
        name_offset: 58,
    }, // 8
    Shortcut {
        offset_low: 0x7cb4,
        name_offset: 60,
    }, // 9
    Shortcut {
        offset_low: 0x7d48,
        name_offset: 62,
    }, // F1
    Shortcut {
        offset_low: 0x7d58,
        name_offset: 65,
    }, // F2
    Shortcut {
        offset_low: 0x7d5c,
        name_offset: 68,
    }, // F3
    Shortcut {
        offset_low: 0x7d60,
        name_offset: 71,
    }, // F4
    Shortcut {
        offset_low: 0x7d64,
        name_offset: 74,
    }, // F5
    Shortcut {
        offset_low: 0x7d6c,
        name_offset: 77,
    }, // F7
    Shortcut {
        offset_low: 0x7d74,
        name_offset: 80,
    }, // F9
    Shortcut {
        offset_low: 0x7d4c,
        name_offset: 83,
    }, // F10
    Shortcut {
        offset_low: 0x7d50,
        name_offset: 87,
    }, // F11
    Shortcut {
        offset_low: 0x7d54,
        name_offset: 91,
    }, // F12
    Shortcut {
        offset_low: 0x7ce0,
        name_offset: 95,
    }, // [
    Shortcut {
        offset_low: 0x7ce4,
        name_offset: 97,
    }, // ]
    Shortcut {
        offset_low: 0x7d00,
        name_offset: 99,
    }, // ,
    Shortcut {
        offset_low: 0x7dd0,
        name_offset: 101,
    }, // .
    Shortcut {
        offset_low: 0x7e20,
        name_offset: 103,
    }, // /
    Shortcut {
        offset_low: 0x7e04,
        name_offset: 105,
    }, // ;
    Shortcut {
        offset_low: 0x7cd0,
        name_offset: 107,
    }, // '
    Shortcut {
        offset_low: 0x7cd8,
        name_offset: 109,
    }, // Backslash
    Shortcut {
        offset_low: 0x7d88,
        name_offset: 119,
    }, // `
    Shortcut {
        offset_low: 0x7d90,
        name_offset: 121,
    }, // Home
    Shortcut {
        offset_low: 0x7d34,
        name_offset: 126,
    }, // End
    Shortcut {
        offset_low: 0x7d98,
        name_offset: 130,
    }, // Insert
    Shortcut {
        offset_low: 0x7d20,
        name_offset: 137,
    }, // Delete
    Shortcut {
        offset_low: 0x7cdc,
        name_offset: 144,
    }, // Backspace
];
