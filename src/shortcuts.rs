//! Stable shortcut IDs in Isles.dat. Append entries; never reorder them.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct Shortcut {
    pub offset: i32,
    pub name: [i8; 12],
}
impl Shortcut {
    const fn new(offset: i32, text: &[u8]) -> Self {
        let mut name = [0; 12];
        let mut i = 0;
        while i < text.len() {
            name[i] = text[i] as i8;
            i += 1;
        }
        Self { offset, name }
    }
}
pub static isles_shortcuts: [Shortcut; 55] = [
    Shortcut::new(0x27d3c, b"="),
    Shortcut::new(0x27db4, b"-"),
    Shortcut::new(0x27cd4, b"B"),
    Shortcut::new(0x27cf0, b"C"),
    Shortcut::new(0x27d44, b"F"),
    Shortcut::new(0x27d80, b"G"),
    Shortcut::new(0x27d8c, b"H"),
    Shortcut::new(0x27d94, b"I"),
    Shortcut::new(0x27da0, b"J"),
    Shortcut::new(0x27da4, b"K"),
    Shortcut::new(0x27da8, b"L"),
    Shortcut::new(0x27db0, b"M"),
    Shortcut::new(0x27db8, b"N"),
    Shortcut::new(0x27dbc, b"O"),
    Shortcut::new(0x27dc8, b"P"),
    Shortcut::new(0x27e30, b"T"),
    Shortcut::new(0x27e44, b"U"),
    Shortcut::new(0x27e4c, b"V"),
    Shortcut::new(0x27e54, b"X"),
    Shortcut::new(0x27e58, b"Y"),
    Shortcut::new(0x27e5c, b"Z"),
    Shortcut::new(0x27c90, b"0"),
    Shortcut::new(0x27c94, b"1"),
    Shortcut::new(0x27c98, b"2"),
    Shortcut::new(0x27c9c, b"3"),
    Shortcut::new(0x27ca0, b"4"),
    Shortcut::new(0x27ca4, b"5"),
    Shortcut::new(0x27ca8, b"6"),
    Shortcut::new(0x27cac, b"7"),
    Shortcut::new(0x27cb0, b"8"),
    Shortcut::new(0x27cb4, b"9"),
    Shortcut::new(0x27d48, b"F1"),
    Shortcut::new(0x27d58, b"F2"),
    Shortcut::new(0x27d5c, b"F3"),
    Shortcut::new(0x27d60, b"F4"),
    Shortcut::new(0x27d64, b"F5"),
    Shortcut::new(0x27d6c, b"F7"),
    Shortcut::new(0x27d74, b"F9"),
    Shortcut::new(0x27d4c, b"F10"),
    Shortcut::new(0x27d50, b"F11"),
    Shortcut::new(0x27d54, b"F12"),
    Shortcut::new(0x27ce0, b"["),
    Shortcut::new(0x27ce4, b"]"),
    Shortcut::new(0x27d00, b","),
    Shortcut::new(0x27dd0, b"."),
    Shortcut::new(0x27e20, b"/"),
    Shortcut::new(0x27e04, b";"),
    Shortcut::new(0x27cd0, b"'"),
    Shortcut::new(0x27cd8, b"Backslash"),
    Shortcut::new(0x27d88, b"`"),
    Shortcut::new(0x27d90, b"Home"),
    Shortcut::new(0x27d34, b"End"),
    Shortcut::new(0x27d98, b"Insert"),
    Shortcut::new(0x27d20, b"Delete"),
    Shortcut::new(0x27cdc, b"Backspace"),
];
