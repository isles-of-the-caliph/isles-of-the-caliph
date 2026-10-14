//! Gameplay-time repeat scheduling, with no catch-up bursts.
use crate::types::IslesRepeat;
#[cfg_attr(isles_test, no_mangle)]
/// # Safety
/// `r` must point to an initialized, writable IslesRepeat for the duration of
/// the call, with no concurrent access or overlapping live references.
pub unsafe extern "C" fn isles_repeat_poll(
    mut r: *mut IslesRepeat,
    mut now: u32,
    mut held: i32,
    mut pressed: i32,
    mut target: i32,
    mut eligible: i32,
) -> i32 {
    if eligible == 0 || held == 0 {
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*r).active), 0);
        return 0;
    }
    if pressed != 0 {
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*r).active), 1);
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*r).target), target);
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*r).last), now);
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*r).interval), 1000_u32);
        return 0;
    }
    if ((r).read_unaligned()).active == 0 {
        return 0;
    }
    if ((r).read_unaligned()).target != target {
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*r).active), 0);
        return 0;
    }
    if now.wrapping_sub(((r).read_unaligned()).last) < ((r).read_unaligned()).interval {
        return 0;
    }
    core::ptr::write_unaligned(core::ptr::addr_of_mut!((*r).last), now);
    if ((r).read_unaligned()).interval > 500_u32 {
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*r).interval),
            ((r).read_unaligned()).interval.wrapping_sub(100_u32),
        );
    }
    1
}
