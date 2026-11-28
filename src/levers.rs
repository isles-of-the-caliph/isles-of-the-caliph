//! Per-lever approach latches. Native switch animation and scripted calls stay native.
#[derive(Clone, Copy)]
struct Latch {
    entity: i32,
    x: i32,
    y: i32,
}
static mut latches: [Latch; 32] = [Latch {
    entity: 0,
    x: 0,
    y: 0,
}; 32];
static mut r_held: bool = false;
static mut manual: bool = false;
unsafe fn get(p: *mut i8, offset: usize) -> i32 {
    (p.add(offset) as *const i32).read_unaligned()
}
#[cfg_attr(isles_test, no_mangle)]
/// # Safety
/// Call only on the game thread, with no outstanding latch references.
pub unsafe extern "C" fn lever_reset() {
    manual = false;
    for latch in &mut *core::ptr::addr_of_mut!(latches) {
        latch.entity = 0;
    }
}
#[cfg_attr(isles_test, no_mangle)]
/// # Safety
/// Base and the current player must be valid supported engine objects.
pub unsafe extern "C" fn lever_frame(base: *mut i8) {
    let key = get(base, 0x27df0) as *const i32;
    let pressed = !key.is_null() && key.read_unaligned() != 0;
    manual = pressed && !r_held;
    r_held = pressed;
    let player = get(base, 0x26c10) as *mut i8;
    if player.is_null() || get(base, 0x27eac) != 0 {
        lever_reset();
        return;
    }
    for latch in &mut *core::ptr::addr_of_mut!(latches) {
        if latch.entity == 0 {
            continue;
        }
        let dx = get(player, 16) as i64 - latch.x as i64;
        let dy = get(player, 20) as i64 - latch.y as i64;
        // Short-circuit bounds before squaring: large map coordinates cannot overflow.
        if dx.abs() >= 16384
            || dy.abs() >= 16384
            || (dx as i32) * (dx as i32) + (dy as i32) * (dy as i32) >= 16384 * 16384
        {
            latch.entity = 0;
        }
    }
}
#[cfg_attr(isles_test, no_mangle)]
/// # Safety
/// Call on the game thread with a valid native switch and operate_switch import.
pub unsafe extern "C" fn lever_use(base: *mut i8, entity: *mut i8) {
    if entity.is_null() {
        return;
    }
    let entries = &mut *core::ptr::addr_of_mut!(latches);
    if entries.iter().any(|l| l.entity == entity as i32) {
        if !manual {
            return;
        }
    } else if let Some(latch) = entries.iter_mut().find(|l| l.entity == 0) {
        *latch = Latch {
            entity: entity as i32,
            x: get(entity, 16),
            y: get(entity, 20),
        };
    } else {
        return;
    }
    // Consume the fresh R press before native animation can yield/reenter.
    // Keep the approach latch: walking must not immediately toggle it back.
    manual = false;
    let operate: unsafe extern "C" fn(*mut i8) = core::mem::transmute(get(base, 0x650));
    operate(entity);
}
