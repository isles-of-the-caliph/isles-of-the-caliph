# Build, test, and install

Run commands from the repository root. Runtime building needs no game copy or downloaded engine SDK.

## Requirements

- Rust **1.99.0**, pinned in `rust-toolchain.toml`, with `i586-unknown-linux-gnu`. Install rustup, then run `rustup show` from this repository to install the pinned toolchain and target. The runtime has no third-party Rust dependencies.
- Python 3.9 or newer, using the standard library.
- GCC/cc with `-m32` support for the test fixtures, and GNU binutils (`as`, `ld`, `objcopy`, `objdump`, `nm`, `readelf`).
- x86 Linux capable of executing 32-bit binaries. Host C tests also need the normal C development headers/libraries.
- A supported user-owned game installation for installation and live testing; Linux/Proton is the tested platform.

The standalone i386 tests are freestanding. A sandbox can still reject their system calls (SIGSYS). Run them in an environment allowing 32-bit execution; this is distinct from a failing assertion. Do not assume a native Windows build workflow exists.

## Build and automated checks

```sh
cargo fmt --check
cargo clippy --offline --all-targets -- -D warnings
cargo clippy --offline --all-targets --features loader -- -D warnings
python3 tools/build_runtime.py
python3 tools/build.py test
python3 tools/test_runtime.py
```

The last command rebuilds the runtime, then executes compiled fixtures. Run commands sequentially. The build emits `build/runtime/core.bin`, `loader.bin`, patch metadata, symbols and intermediate ELF files. `assets/introduction.txt` is validated and normalized into `build/runtime/introduction.txt`; blank content, semicolons and unsafe control characters are rejected. Paragraph breaks currently fold into spaces. The separate native introduction heading is blank.

A linker warning about an RWX segment is currently expected for this injected runtime; build assertions and tests must still pass. Core must fit below32768 bytes; loader must fit below1536 bytes. The Rust port has a 29528-byte core and 1383-byte loader with the recorded toolchain. Both remain below the existing budgets.

The freestanding library uses the external regression harness instead of Cargo's standard test harness. Its panic handler is excluded when Clippy checks the synthetic test target.

`build.py test` runs the 15 original C reference suites and 15 Rust suites. The Rust tests link the same C assertions to Rust implementations, including movement/collision and native Windows callback mocks. The parity suite compares 2,000 deterministic inputs across C and Rust for state transitions, menus, boosts, time and exact profile bytes. `tools/test_rust.py` runs only the Rust suites.

`test_runtime.py` exercises the Rust loader and relocated Rust core together, plus the actual assembly resource hooks. It covers loader failure/fallback, immediate settings, sliders, shortcuts, boost repeat, clock/timer behavior and new-game lifecycle. These fixtures do not replace live engine validation.

The current implementation is `src/*.rs`; `tests/reference/` preserves the C implementation as an independent behavior oracle and supports the legacy tools. Production builds compile no C implementation. The assembly hooks and Python build/installer/package utilities remain in their existing languages.

The runtime uses `no_std`, x87 floating point, C layouts, explicit unaligned engine accesses, C engine calls and Win32 `stdcall` imports. Whole-program optimization keeps it within its code budget. Switch lookup tables are disabled to avoid absolute pointer tables. The build audits link-time relocations before stripping them, rejecting absolute references in every loaded section. Do not export mutable module state with `no_mangle`: that can introduce a GOT entry that will not survive relocation.

`cargo check --release --offline` checks the crate. Use `tools/build_runtime.py` for installable output; it also builds the separate fixed-address loader and enforces all patch/size guards. See `RUST_PORT.md` for the migration details.

## Private installer verification

```sh
python3 tools/verify_runtime_install.py "/absolute/path/to/vanilla/RPG_001.exe"
```

Use the verified original executable, not the patched installed one. The verifier creates disposable game folders and covers clean/repeat install, integrity, exact restore, changed module/backup rejection, and introduction validation/repair. Keep the fixture outside Git and CI artifacts. A Steam-owned vanilla backup from the previous development environment can be used locally.

## Package locally

```sh
python3 tools/package_release.py
python3 tools/package_source.py
```

Outputs are under ignored `dist/`: runtime ZIP, source ZIP, and a SHA-256 file for each. The release also contains internal SHA256SUMS.txt. Package creation does not publish anything. Inspect archive contents and verify an extracted source archive can build without the Steam directory. Introduction wording must match the last build or release packaging fails.

## Install into a game copy

Close the game first. Replace the placeholder with the actual game directory:

```sh
python3 tools/install_runtime.py install "/absolute/path/to/Islands of the Caliph"
python3 tools/install_runtime.py check "/absolute/path/to/Islands of the Caliph"
```

The installer validates the game, retains an original backup, patches the executable, assembles isles.bin locally, and updates the English introduction. Launch normally through Steam. Installations need Python but no compiler, SDK or resident injector. On Windows the documented installer invocation is `py -3`; native Windows runtime validation is outstanding.

To remove the mod:

```sh
python3 tools/install_runtime.py restore "/absolute/path/to/Islands of the Caliph"
```

Restore retains saves and mod profiles. Back up complete save slots, including Isles.dat. Use copied saves for live automation; see `../ai-docs/LIVE_TESTING.md`.

Legacy `tools/build.py build`, `tools/install.py`, preview tools and `verify_install.py` support historical controller/pilot work. Do not use them instead of the runtime release tools above.
