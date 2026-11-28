# Architecture

The game is a Windows Acknex executable running under Proton in the validated environment. This is a version-locked binary patch plus an injected mod runtime, not a supported engine plugin API.

- `src/controller.rs`, `runtime_entry.S`: native movement, mouse, interaction, collision and input bridges.
- `src/runtime_loader.rs`, `runtime_entry.S`: small injected loader/event hooks and fallback dispatch.
- `src/native_runtime.rs`: frame loop, menu input/rendering, actions, lifecycle coordination.
- `src/mod_menu.rs`, `mod_rules.rs`, `repeat.rs`, `shortcuts.rs`: menu model, feature rules, repeat timing and shortcuts.
- `src/native_actions.rs`, `native_spawn.rs`, `enemy_catalog.rs`: native state actions and enemy placement.
- `src/native_profile.rs`, `profile_codec.rs`: per-save persistence and validation.
- `src/native_options.rs`: in-place Options application, UTF-16 labels, active audio refresh.
- `tools/build_runtime.py`: builds mod-owned core/loader and hash-guarded patch metadata.
- `tools/assemble_runtime.py`: derives the native movement fallback from the player's original executable locally.
- `tools/install_runtime.py`: supported-build checks, backup, installation, integrity and restoration.
- `tools/help_text.py`: introduction asset validation and exact legacy text corruption repair.

Most engine numeric values use 22.10 fixed point. Audio option gains use floats. Engine globals may store pointers rather than values, and calling conventions differ: inspect the native callers instead of assuming stdcall. Native string contents are UTF-16; menu draw text has its own API. File offsets, decoded-script offsets, script data-base-relative addresses and relocated runtime symbols are different address spaces.

The distributable core contains mod code only. The assembled `isles.bin` contains locally extracted native fallback code and is not a distribution artifact. Loader and core size bounds are enforced during build. The loader preserves prior controls if the module is unavailable; audio/display extension features require the module.

The UI reads existing game textures at runtime; an optional root `isles-menu.png` overrides the panel. Screenshots of the original development machine use that override and therefore differ from the default distributable appearance.

The freestanding Rust crate uses shared `repr(C)` layouts in `src/types.rs`. It has no allocator, standard library, or third-party crate dependencies. The target is i586 Linux solely as an ELF/x87 code-generation target: no Linux calls enter the game runtime. Existing assembly preserves native registers/flags and dispatches into the Rust ABI. Python remains responsible for guarded installation and packaging. `tests/reference/` is frozen C behavior evidence, not a production build input. See [Rust port](RUST_PORT.md).
