# Rust port — October 13, 2026

The current mod core and loader are implemented in Rust. The port preserves the supported game/build, engine offsets, frame/event entry points, movement and collision behavior, menus, shortcuts, resource rules, enemy unlocks/spawning, Options/audio changes and save-bound profile format. The assembly register/flag bridges and the verified legacy fallback patch bytes remain in place. Build, verification and packaging utilities remain Python. A separate Rust installer backend and native Linux Ply GUI now complement the Python installer; see ../installer/README.md.

## Source and build

`src/lib.rs` selects the core or loader. The gameplay/adapters have corresponding Rust modules; `types.rs` defines shared C-compatible layouts and `shortcuts.rs` owns the stable saved key IDs. `tests/reference/` retains the original C files byte-for-byte as behavioral evidence and as inputs to legacy tools. The current build does not compile those files.

The initial low-level translation used C2Rust 0.22.1 as an authoring aid. The resulting Rust is checked-in source, with corrected Windows calling conventions, explicit unaligned accesses, shared layouts/tables and freestanding build support. No transpiler or C compiler is needed to build the production Rust code. GCC remains necessary for the independent C assertion fixtures and legacy maintenance tools.

Rust 1.99.0 is pinned in rust-toolchain.toml. The i586-unknown-linux-gnu target provides ELF i386 objects and x87 floating point matching the engine. This target choice introduces no Linux runtime dependency: the crate uses no_std, has no allocator or third-party dependencies, and accesses the game's resolved native/Win32 imports. Engine callbacks use C ABI; Win32 imports use stdcall. Unsafe code is required at that boundary, where addresses refer to the verified game process and operations execute on the game thread.

Use the commands in BUILD.md. Cargo checks the crate; tools/build_runtime.py builds the installable core and separate loader, applies the existing linker layout and produces guarded patch metadata. RUSTC can select an explicit compiler. The build does not download anything once the pinned toolchain and target are installed.

## Integration constraints

- Engine values remain signed 22.10 fixed point except the native audio gain floats. The audio adapter retains the engine's positive-unit mute behavior.
- Engine/shared storage and patched instruction operands can be unaligned. Raw loads and stores explicitly use unaligned operations.
- The core is position independent, while the loader occupies the existing fixed patch area. Jump/lookup tables are disabled. The build retains and audits link-time relocation records, rejecting absolute references in loaded sections before stripping records.
- Keep mutable profile/menu state private. Exported statics can introduce absolute GOT pointers even when a final ELF reports no remaining relocations. The build maps their private symbol offsets for the integration fixture.
- The existing 32768-byte core, 1536-byte loader and 16384-byte state limits still apply. Whole-program optimization and section garbage collection are required. The measured core is 29528 bytes and loader is 1383 bytes.
- Isles.dat remains exactly 84 bytes, with the same schema migration, checksums, native-save binding, progression rules and temporary-file replacement. Native saves remain read-only to the mod's profile code.
- Invalid module/backup/executable rejection, loader fallback, local extraction of native fallback code and redistribution exclusions remain intact.

## Validation

`tools/build.py test` runs 15 original C suites and 15 Rust suites. The Rust fixtures reuse the original assertions but replace implementation includes with C ABI declarations and link Rust archives. The movement fixtures enable the current runtime settings path. Test-only exports permit isolated checks of collision helpers and load/autosave state; they are absent from the release core.

The Rust parity suite also checks 2,000 deterministic input sequences against C, comparing exact profile state, menu/resource state, encoded profile bytes, decode results, boosts, timer ticks and time-of-day conversions. The test-only freestanding headers allow 32-bit assertions without a 32-bit libc installation.

`tools/test_runtime.py` executes the Rust loader and relocated Rust core together against mocked engine/Windows imports. It also executes the actual assembly resource hooks. The fixtures cover runtime relocation, settings, sliders, shortcut capture, boost repeat, clock and timer behavior, lifecycle reset, invalid/missing module handling and fallback.

The private installer verifier passed clean/repeat installation, integrity, exact restoration, text idempotence and rejection of unknown executables, changed modules and corrupted backups in temporary directories using a verified vanilla executable. That executable is never packaged.

The extracted source archive rebuilds byte-identical core, loader and patch metadata. The extracted release passes checksum verification and install/check/reinstall/restore with Python alone. Archive inspection confirms proprietary inputs, player saves, the assembled game module and optional artwork are excluded. Local archives are generated in dist/; nothing was published.

These are automated compatibility checks. The user installed the Rust port and reported camera spinning. Read-only observation confirmed the fault; the corrected build has not yet been installed or live-verified. Prior live C-version findings do not establish live Rust compatibility. Full campaign and native Windows validation remain outstanding.

Clippy cleanup: core and loader pass all-target Clippy with warnings denied, and formatting passes. All 30 reference/Rust suites and compiled runtime/resource-hook fixtures pass after cleanup. Bounds checks and callback handling were simplified, unsafe API contracts documented, and redundant casts/returns removed. Existing local distribution archives and their installer results describe the preceding Rust-port snapshot; archives were not regenerated for this cleanup.
