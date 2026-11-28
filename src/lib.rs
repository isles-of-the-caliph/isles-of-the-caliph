//! Freestanding i386 runtime for Steam build 20356265 / game 1.3.4.
//! Engine addresses and callbacks are valid only in the verified game process.
#![no_std]
#![allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_mut,
    unused_assignments,
    unused_parens,
    dead_code
)]

#[cfg(not(feature = "loader"))]
pub mod controller;
#[cfg(all(feature = "debug-tools", not(feature = "loader")))]
pub mod debug_travel;
#[cfg(not(feature = "loader"))]
pub mod enemy_catalog;
#[cfg(not(feature = "loader"))]
pub mod inventory;
#[cfg(not(feature = "loader"))]
pub mod levers;
#[cfg(not(feature = "loader"))]
pub mod mod_menu;
#[cfg(not(feature = "loader"))]
pub mod mod_rules;
#[cfg(not(feature = "loader"))]
pub mod native_actions;
#[cfg(not(feature = "loader"))]
pub mod native_options;
#[cfg(not(feature = "loader"))]
pub mod native_profile;
#[cfg(not(feature = "loader"))]
pub mod native_runtime;
#[cfg(not(feature = "loader"))]
pub mod native_spawn;
#[cfg(not(feature = "loader"))]
pub mod profile_codec;
#[cfg(not(feature = "loader"))]
pub mod repeat;
#[cfg(feature = "loader")]
pub mod runtime_loader;
#[cfg(not(feature = "loader"))]
pub mod shortcuts;
#[cfg(not(feature = "loader"))]
pub mod types;

#[cfg(not(test))]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    // A failed internal invariant must not unwind through the native game ABI.
    unsafe { core::arch::asm!("ud2", options(noreturn, nostack)) }
}

// LLVM recognizes C-string scans and may lower them to strlen. No libc is
// available inside the injected module. Volatile loads prevent recursion.
#[no_mangle]
/// # Safety
/// `text` must point to a readable NUL-terminated byte string within one allocation.
pub unsafe extern "C" fn strlen(mut text: *const i8) -> usize {
    let start = text;
    while core::ptr::read_volatile(text) != 0 {
        text = text.add(1);
    }
    text.offset_from(start) as usize
}
