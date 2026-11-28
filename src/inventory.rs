//! Native 36-slot inventory. Each slot is ten fixed-point fields.
//! Preserve entire records and one-based equipment/selection references on sort.
use crate::native_runtime::{inventory_text, solid};
const F: i32 = 1024;
unsafe fn get(base: *mut i8, offset: usize) -> i32 {
    (base.add(offset) as *const i32).read_unaligned()
}
unsafe fn put(base: *mut i8, offset: usize, value: i32) {
    (base.add(offset) as *mut i32).write_unaligned(value);
}
unsafe fn key(base: *mut i8, offset: usize) -> bool {
    let p = get(base, offset) as *const i32;
    !p.is_null() && p.read_unaligned() != 0
}
#[inline(never)]
unsafe fn shown(base: *mut i8, offset: usize) -> bool {
    let p = get(base, offset) as *const i8;
    !p.is_null() && (p.add(28) as *const i32).read_unaligned() & 16384 != 0
}
#[cfg_attr(isles_test, no_mangle)]
pub extern "C" fn inventory_group(category: i32, quest: i32) -> i32 {
    if category == 0 {
        5
    } else if quest == F || category == 55 * F {
        0
    } else if category == 12 * F {
        1
    } else if category == 52 * F {
        2
    } else if category == 54 * F || category == 59 * F || category == 20 * F {
        3
    } else {
        4
    }
}
unsafe fn rank(base: *mut i8, slot: usize) -> i32 {
    inventory_group(
        get(base, 0x2763c + slot * 40),
        get(base, 0x2763c + slot * 40 + 32),
    )
}
#[cfg_attr(isles_test, no_mangle)]
/// # Safety
/// The supported script data must be writable and no item transaction may be active.
#[inline(never)]
pub unsafe extern "C" fn inventory_sort(base: *mut i8) {
    // Stable adjacent swaps: no merging, deletion, rounding or reconstruction.
    for i in 1..36 {
        let mut j = i;
        while j > 0 && rank(base, j) < rank(base, j - 1) {
            for field in 0..10 {
                let a = 0x2763c + (j - 1) * 40 + field * 4;
                let b = a + 40;
                let value = get(base, a);
                put(base, a, get(base, b));
                put(base, b, value);
            }
            for offset in [0x26cf8, 0x29054, 0x26608, 0x27358, 0x29084] {
                let old = get(base, offset);
                if old == j as i32 * F {
                    put(base, offset, old + F);
                } else if old == (j as i32 + 1) * F {
                    put(base, offset, old - F);
                }
            }
            j -= 1;
        }
    }
    for (slot, x, y) in [
        (0x6cf8u16, 0x6d04u16, 0x6d08u16),
        (0x9054, 0x9060, 0x9064),
        (0x6608, 0x6610, 0x6614),
        (0x7358, 0x7360, 0x7364),
        (0x9084, 0x907c, 0x9080),
    ] {
        let (slot, x, y) = (
            0x20000 + slot as usize,
            0x20000 + x as usize,
            0x20000 + y as usize,
        );
        let index = get(base, slot) / F - 1;
        if (0..36).contains(&index) {
            put(base, x, (31 + index % 6 * 41) * F);
            put(base, y, (31 + index / 6 * 41) * F);
        }
    }
}
// Native equipment outlines are persistent inventory buttons 39..42. Updating
// cached coordinates alone does not move them. Match the native equip/reset
// calls: type 1, the equipped/invisible bitmap in all four states, no callbacks.
unsafe fn refresh_equipment_markers(base: *mut i8) {
    let set_button: unsafe extern "C" fn(
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
    ) = core::mem::transmute(get(base, 0x28560));
    for (i, slot) in [0x26cf8, 0x29054, 0x26608, 0x27358].into_iter().enumerate() {
        let index = get(base, slot) / F - 1;
        let equipped = (0..36).contains(&index) && get(base, 0x2763c + index as usize * 40) != 0;
        let (x, y, bitmap) = if equipped {
            (
                (31 + index % 6 * 41) * F,
                (31 + index / 6 * 41) * F,
                get(base, 0x27498),
            )
        } else {
            (31 * F, 31 * F, get(base, 0x27544))
        };
        set_button(
            get(base, 0x275c8),
            (39 + i as i32) * F,
            F,
            x,
            y,
            bitmap,
            bitmap,
            bitmap,
            bitmap,
            0,
            0,
            0,
        );
    }
}
// draw_text retains raw text pointers until the engine submits the frame.
static mut count_labels: [[u8; 16]; 72] = [[0; 16]; 72];
static mut held: bool = false;
static mut mouse_held: bool = false;
#[cfg_attr(isles_test, no_mangle)]
/// # Safety
/// Call on the game thread with valid engine imports and panel objects.
#[inline(never)]
pub unsafe extern "C" fn inventory_frame(base: *mut i8) {
    let pressed = key(base, 0x27e5c);
    let edge = pressed && !held;
    held = pressed;
    let mouse = key(base, 0x2809c);
    let click = mouse && !mouse_held;
    mouse_held = mouse;
    if get(base, 0x275c0) != F
        || get(base, 0x2803c) != 0
        || get(base, 0x27eac) != 0
        || !shown(base, 0x275c8)
        || shown(base, 0x273f4)
        || get(base, 0x27f4c) != 0
    {
        return;
    }
    let dialogue = shown(base, 0x26a74);
    let input = shown(base, 0x273d8);
    let trading = get(base, 0x28044) != 0 && shown(base, 0x2804c);
    let ready = !dialogue
        && !input
        && get(base, 0x27bf0) == 0
        && get(base, 0x27f38) == 0
        && get(base, 0x2ad9c) == 0;
    let mut hit = false;
    if click {
        let pos = get(base, 0x280b8) as *const i32;
        let size = get(base, 0x29034) as *const i32;
        if !pos.is_null()
            && !size.is_null()
            && size.read_unaligned() > 0
            && size.add(1).read_unaligned() > 0
        {
            let x = (pos.read_unaligned() + 15 * F) * 640 / size.read_unaligned();
            let y = (pos.add(1).read_unaligned() + 16 * F) * 360 / size.add(1).read_unaligned();
            hit = (188..=274).contains(&x) && (17..=29).contains(&y);
        }
    }
    if ready && (edge || hit) && key(base, 0x2afb0) {
        inventory_sort(base);
        // Native refresh rebuilds all icons; selected item is restored afterwards.
        let selected = get(base, 0x29084);
        let refresh: unsafe extern "C" fn() = core::mem::transmute(get(base, 0x6e0));
        refresh();
        put(base, 0x29084, selected);
        let index = selected / F - 1;
        let origin = if index >= 36 && trading { 364 } else { 31 };
        put(base, 0x2907c, (origin + index % 6 * 41) * F);
        put(base, 0x29080, (31 + index % 36 / 6 * 41) * F);
        let select: unsafe extern "C" fn(i32, i32, i32, i32, i32, i32) =
            core::mem::transmute(get(base, 0x5d0));
        select(0, 0, 0, 0, 0, 0);
        refresh_equipment_markers(base);
    }
    for i in 0..if trading { 72 } else { 40 } {
        let equipment = !trading && i >= 36;
        let merchant = trading && i >= 36;
        // Native buttons 43..46: helm, armor, weapon, shield.
        let index = if equipment {
            let slot = get(base, [0x27358, 0x26608, 0x26cf8, 0x29054][i - 36]) / F;
            if !(1..=36).contains(&slot) {
                continue;
            }
            slot as usize - 1
        } else {
            i % 36
        };
        let at = if merchant { 0x2a76c } else { 0x2763c } + index * 40;
        let cat = get(base, at);
        if cat == 0 {
            continue;
        }
        let (x, y) = if equipment {
            (365 + (i as i32 - 36) / 2 * 123, 32 + (i as i32 % 2) * 41)
        } else {
            (
                if merchant { 365 } else { 32 } + (index as i32 % 6) * 41,
                32 + (index as i32 / 6) * 41,
            )
        };
        // Native logical bounds: dialogue at (398,32), bitmap 209x136;
        // input bitmap alpha occupies (215,112)..(424,248). Skip intersecting
        // cells only; untouched inventory cells remain decorated during dialogs.
        if (input && x < 424 && x + 38 > 215 && y < 248 && y + 38 > 112)
            || (dialogue && x + 38 > 398 && y < 168)
        {
            continue;
        }
        // Native equipment has three grades: shoddy, fair, exceptional.
        let grade = if cat == 12 * F || cat == 52 * F {
            get(base, at + 20) / F
        } else {
            0
        };
        let (r, g, b) = match grade {
            1 => (157, 157, 157),
            2 => (30, 255, 0),
            3 => (0, 112, 221),
            _ => (255, 255, 255),
        };
        for edge in 0..4 {
            let vertical = edge >= 2;
            solid(
                base,
                x + if edge == 3 { 37 } else { 0 },
                y + if edge == 1 { 37 } else { 0 },
                if vertical { 1 } else { 38 },
                if vertical { 38 } else { 1 },
                b,
                g,
                r,
            );
        }
        let count = get(base, at + 24) / F;
        if count > 1 && (cat == 54 * F || cat == 59 * F || cat == 20 * F) {
            // A trailing space disambiguates one-digit ANSI strings from UTF-16
            // in the engine's raw-string detection. Equipment field 6 is value.
            let buf = &mut (*core::ptr::addr_of_mut!(count_labels))[i];
            // Bytes 12..15 stay zero; only the current digit suffix is drawn.
            buf[11] = b' ';
            let mut n = count;
            let mut start = 10;
            while n > 0 {
                buf[start] = b'0' + (n % 10) as u8;
                n /= 10;
                start -= 1;
            }
            let width = (10 - start) as i32 * 6;
            solid(base, x + 36 - width, y + 26, width + 1, 10, 0, 0, 0);
            inventory_text(
                base,
                x + 36 - width,
                y + 25,
                buf.as_ptr().add(start + 1) as *const i8,
            );
        }
    }
    if dialogue || input {
        return;
    }
    // Fits above the grid, inside the native panel. Z is scoped to inventory.
    solid(base, 188, 17, 86, 12, 25, 25, 25);
    inventory_text(
        base,
        190,
        19,
        if ready {
            c"[Z] Auto Sort".as_ptr()
        } else {
            c"Finish moving item".as_ptr()
        },
    );
}
