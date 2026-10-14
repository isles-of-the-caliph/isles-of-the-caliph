# Architecture

The game is a Windows Acknex executable running under Proton in the validated environment. This is a version-locked binary patch plus an injected mod runtime, not a supported engine plugin API.

- `src/controller.c`, `entry.S`, `symbols.h`: native movement, mouse, interaction, collision and input bridges.
- `src/runtime_loader.c`, `runtime_entry.S`: small injected loader/event hooks and fallback dispatch.
- `src/native_runtime.c`: frame loop, menu input/rendering, actions, lifecycle coordination.
- `src/mod_menu.c`, `mod_rules.c`, `repeat.h`, `shortcuts.h`: menu model, feature rules, repeat timing and shortcuts.
- `src/native_actions.c`, `native_spawn.c`, `enemy_catalog.c`: native state actions and enemy placement.
- `src/native_profile.c`, `profile_codec.c`: per-save persistence and validation.
- `src/native_options.c`: in-place Options application, UTF-16 labels, active audio refresh.
- `tools/build_runtime.py`: builds mod-owned core/loader and hash-guarded patch metadata.
- `tools/assemble_runtime.py`: derives the native movement fallback from the player's original executable locally.
- `tools/install_runtime.py`: supported-build checks, backup, installation, integrity and restoration.
- `tools/help_text.py`: introduction asset validation and exact legacy text corruption repair.

Most engine numeric values use22.10 fixed point. Audio option gains use floats. Engine globals may store pointers rather than values, and calling conventions differ: inspect the native callers instead of assuming stdcall. Native string contents are UTF-16; menu draw text has its own API. File offsets, decoded-script offsets, script data-base-relative addresses and relocated runtime symbols are different address spaces.

The distributable core contains mod code only. The assembled isles.bin contains locally extracted native fallback code and is not a distribution artifact. Loader and core size bounds are enforced during build. The loader preserves prior controls if the module is unavailable; audio/display extension features require the module.

The UI reads existing game textures at runtime; an optional root isles-menu.png overrides the panel. Screenshots of the original development machine use that override and therefore differ from the default distributable appearance.
