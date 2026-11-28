# Isles of the Caliph — native installer

## Linux GUI

The native **Ply** interface has the **Ember Caravan** theme: burgundy and copper controls, sandstone lettering, a generated pixel-art island fortress at sunset, and carved geometric borders. An optional original chiptune, **Ember Tide**, is embedded. **Mute** starts checked on every launch; uncheck it to play continuously, and check it to pause. Run `isles-launcher` from the Linux installer ZIP. Python, Rust and separate runtime files are not needed to use it.

- The bottom action row groups status, Patch Game / Remove Patch and Quit. Browse and Quit have matching widths and gaps. The game version uses a lowercase `v` prefix. Status shows **Not patched**, **Patched**, **Update available**, or a specific missing/damaged-file state. It verifies the executable and runtime instead of checking only whether a file exists.
- One button shows **Patch Game** for the original game and **Remove Patch** when a patch is installed. It installs the bundled runtime or restores the verified original executable, preserving saves and profiles. To update an older patch, remove it and then patch again.
- Steam's normal and Flatpak directories are detected, including additional libraries from `libraryfolders.vdf`. **Browse** opens a native folder dialog when the game is elsewhere; select the folder containing `RPG_001.exe`. A valid custom choice is remembered under `$XDG_CONFIG_HOME/isles-installer/game-path` (normally `~/.config/isles-installer/game-path`).
- Status checks for outside changes automatically every eight seconds; there is no Refresh button. Patch controls are disabled while the selected game is running, files are unrecognized, a dialog is open, or another operation is in progress.
- The only keyboard shortcut is **Q** to quit. Controls otherwise use the mouse. The compact window is 640 × 288. The retained mod version label sits beneath CALIPH. Both title lines are static and centered. Drag the title, status or background to move the window on Linux. Buttons (including disabled ones), Mute and the game-directory box are excluded. Routine verification prose is hidden; progress, missing-file details and errors temporarily expand the window when needed.

Building the GUI also requires `pkg-config` and ALSA development files (`alsa-lib-devel` on Fedora or `libasound2-dev` on Debian/Ubuntu). Check with `pkg-config --modversion alsa`. The [Linux build instructions](../README.md#linux-x86_64) include a tested Bazzite setup using the Freedesktop SDK. Playback uses the desktop’s ALSA/PipeWire/PulseAudio output. If audio is unavailable, the launcher stays usable and returns to muted.

Build the runtime payload first, then the Linux GUI:

```sh
python3 tools/build_runtime.py
cargo build --manifest-path installer/Cargo.toml --features gui --bin isles-launcher --target x86_64-unknown-linux-gnu --release --locked
./installer/target/x86_64-unknown-linux-gnu/release/isles-launcher
python3 tools/package_installer.py linux --gui
```

The GUI uses [Ply 1.1.1](https://plyx.iz.rs/) and its native OpenGL backend, with native Wayland preferred and X11/XWayland fallback. Folder selection uses the desktop portal, with Zenity fallback. A Linux desktop with OpenGL support and a file-picker portal or Zenity is required. The game’s regular Arial-compatible font (the SIL OFL version supplied by Proton), the Ember Caravan background, music and the runtime are embedded; the package includes font and dependency notices. `--game /path/to/folder` selects a directory explicitly. Windows GUI validation is paused; the current GUI target is Linux.

Verification commands:

```sh
cargo test --manifest-path installer/Cargo.toml --features gui --target x86_64-unknown-linux-gnu --locked
cargo clippy --manifest-path installer/Cargo.toml --features gui --target x86_64-unknown-linux-gnu --all-targets -- -D warnings
ISLES_TEST_ORIGINAL=/private/path/to/vanilla/RPG_001.exe cargo test --manifest-path installer/Cargo.toml --features gui --target x86_64-unknown-linux-gnu --test status_roundtrip -- --ignored
```

The private status test uses a temporary game folder and Python 3 to generate its scenery fixtures. Set `PYTHON` to an interpreter path if needed. No automated test should patch the live installation. Diagnostic `--screenshot PATH --frames 100` options capture only this GUI and exit; they send no game input.

## Command-line installer

`isles-installer` installs, checks, and restores Isles of the Caliph on Windows and Linux. The executable embeds the mod runtime, introduction and patch metadata. Players need neither Python nor Rust installed. Only Steam build 20356265 / game 1.3.4 is supported.

Close the game before installing or restoring. The tool also checks for a running instance of the selected game. On Linux this includes Wine/Proton processes. It never closes the game itself.

Linux:

```sh
./isles-installer install "/path/to/Islands of the Caliph"
./isles-installer check "/path/to/Islands of the Caliph"
./isles-installer restore "/path/to/Islands of the Caliph"
```

Windows PowerShell:

```powershell
.\isles-installer.exe install "C:\Program Files (x86)\Steam\steamapps\common\Islands of the Caliph"
.\isles-installer.exe check "C:\Program Files (x86)\Steam\steamapps\common\Islands of the Caliph"
.\isles-installer.exe restore "C:\Program Files (x86)\Steam\steamapps\common\Islands of the Caliph"
```

Launch normally through Steam afterward. F6 opens Mod Settings after loading a save. Keep `isles-original-backup`. Restore keeps player saves and per-save `Isles.dat` profiles. Independently edited introduction text is retained. If `isles.bin` was changed outside the installer, move it aside before reinstalling; unknown files are not overwritten.

The Rust and Python installers share the backup directory and `installed.json` format. Both can upgrade and restore installations made by the other. The executable hash, original backup, native fallback and patch locations are verified. Installation and restoration prepare all content before replacing files, use same-directory atomic replacement, and roll back earlier replacements on ordinary I/O failures. Backup/metadata are retained on restore. This is not a multi-file transaction across power loss; keep the original backup if interrupted. Do not run the Python and Rust installers concurrently. The Rust tool rejects symlinked managed paths and uses a lock file to serialize its own writes.

The English introduction preserves UTF-16 byte order, entry order and existing leading line endings. Unrecognized/custom text is left untouched. Exact historical delimiter corruption is repaired independently of editable introduction wording.

## Build from source

This is a separate Cargo package because the injected runtime is a freestanding i586 library and the installer is a normal host application. Always pass the installer target explicitly: the repository's default target is for the runtime.

First build the mod-owned payload on the supported Linux build environment, from the repository root:

```sh
python3 tools/build_runtime.py
```

Then build the Linux x86-64 installer:

```sh
cargo build --manifest-path installer/Cargo.toml --target x86_64-unknown-linux-gnu --release --locked
```

Output: `installer/target/x86_64-unknown-linux-gnu/release/isles-installer`.

On Windows, install Rust 1.99.0 and the Visual Studio C++ build tools. Supply the same mod-owned payload files generated above at `build/runtime/{core.bin,patches.json,native-patches.json,introduction.txt}` in the checkout, then run:

```powershell
cargo build --manifest-path installer/Cargo.toml --target x86_64-pc-windows-msvc --release --locked
```

Output: `installer/target/x86_64-pc-windows-msvc/release/isles-installer.exe`. Windows does not need a game copy to compile the installer. The runtime payload build itself still uses the existing Linux/binutils workflow.

Cross-compiling on Linux is also supported with the Rust `x86_64-pc-windows-gnu` target and MinGW-w64 tools on PATH (including `x86_64-w64-mingw32-gcc` and `x86_64-w64-mingw32-dlltool`):

```sh
rustup target add x86_64-pc-windows-gnu
cargo build --manifest-path installer/Cargo.toml --target x86_64-pc-windows-gnu --release --locked
```

Rebuild the installer after any runtime or introduction changes; it embeds the files at compile time. Cargo tracks those inputs. No original game executable, extracted native routine, assembled `isles.bin`, player data or optional artwork is embedded.

## Verification and packaging

From the repository root:

```sh
cargo test --manifest-path installer/Cargo.toml --target x86_64-unknown-linux-gnu --locked
cargo clippy --manifest-path installer/Cargo.toml --target x86_64-unknown-linux-gnu --all-targets -- -D warnings
cargo clippy --manifest-path installer/Cargo.toml --target x86_64-pc-windows-gnu --all-targets -- -D warnings
python3 tools/verify_rust_install.py installer/target/x86_64-unknown-linux-gnu/release/isles-installer /private/path/to/vanilla/RPG_001.exe
python3 tools/package_installer.py linux
python3 tools/package_installer.py windows
```

On Windows, use the MSVC target for tests/Clippy and pass the Windows executable to `verify_rust_install.py`. The verifier uses only temporary folders, and checks byte parity against the Python implementation, install/reinstall/check/restore, cross-installer compatibility, rejection of unknown/corrupt files, Unicode paths, introduction repair and unchanged save/profile markers. A verified owner-supplied vanilla executable is required and is never included in archives. Unit tests need no game files and exercise decoding, UTF-16 text and rollback failures.

`package_installer.py` creates standalone per-platform ZIPs and checksums under `dist/`, including dependency license notices. The Linux CLI-only and combined installer packages use the same filename. Run `python3 tools/build_installer.py linux --gui` last when preparing the public Linux bundle so the ZIP includes both executables. It requires the dependency sources downloaded by Cargo. Use `--target x86_64-pc-windows-msvc --binary PATH` for a separately built MSVC executable. The repository’s `tools/build_installer.py` selects the native target and packages the matching flavor. Source packaging includes this crate and its lockfile; source recipients build the runtime payload first. Packaging does not publish anything.

The window has a fixed layout and follows desktop DPI scaling. It may briefly grow taller to show a message, but cannot be resized by dragging its edges. It adjusts while open when desktop scaling changes. Wayland follows the monitors occupied by the window; X11 follows the desktop-wide Xft.dpi setting (X11 does not expose the same per-window monitor scale). Windows handles per-monitor DPI-change notifications, but Windows GUI runtime testing remains paused.
