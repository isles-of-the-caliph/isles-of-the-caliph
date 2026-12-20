# Isles of the Caliph — native installer

## Graphical patcher

Extract the ZIP, open its `isles-installer` folder, and run `isles-patcher` (Linux) or `isles-patcher.exe` (Windows). All executables and notices are inside that folder. GUI-only packages use an `isles-patcher` folder.

The native **Ply** interface has the **Ember Caravan** theme: burgundy and copper controls, sandstone lettering, a generated pixel-art island fortress at sunset, and carved geometric borders. An optional original chiptune, **Ember Tide**, is embedded. **Mute** starts checked on every launch; uncheck it to play continuously, and check it to pause. Run `isles-patcher` from the Linux installer ZIP. Python, Rust and separate runtime files are not needed to use it.

- The bottom action row groups status, Patch Game / Remove Patch and Quit. Browse and Quit have matching widths and gaps. The game version uses a lowercase `v` prefix. Status shows **Not patched**, **Patched**, **Update available**, or a specific missing/damaged-file state. It verifies the executable and runtime instead of checking only whether a file exists.
- One button shows **Patch Game** for the original game and **Remove Patch** when a patch is installed. It installs the bundled runtime or restores the verified original executable, preserving saves and profiles. To update an older patch, remove it and then patch again.
- Steam's normal and Flatpak directories are detected, including additional libraries from `libraryfolders.vdf`. **Browse** opens a native folder dialog when the game is elsewhere; select the folder containing `RPG_001.exe`. A valid custom choice is remembered under `$XDG_CONFIG_HOME/isles-installer/game-path` (normally `~/.config/isles-installer/game-path`).
- Status checks for outside changes automatically every eight seconds; there is no Refresh button. Patch controls are disabled while the selected game is running, files are unrecognized, a dialog is open, or another operation is in progress.
- The only keyboard shortcut is **Q** to quit. Controls otherwise use the mouse. The compact window is 640 × 288. The retained mod version label sits beneath CALIPH. Both title lines are static and centered. Drag the title, status or background to move the window on Linux. Buttons (including disabled ones), Mute and the game-directory box are excluded. Routine verification prose is hidden; progress, missing-file details and errors temporarily expand the window when needed.

The Linux GUI links to the system ALSA runtime for playback. It starts muted and opens the audio device when you unmute. The [build guide](../README.md#build-all-downloads) covers Linux and Windows builds.

Build, test and package the native GUI and CLI together, then launch the GUI from the checkout root inside `nix develop`.

```sh
python3 tools/build_installer.py linux --gui --test
./installer/target/x86_64-unknown-linux-gnu/release/isles-patcher
```

The GUI uses [Ply 1.1.1](https://plyx.iz.rs/) and its native OpenGL backend, with native Wayland preferred and X11/XWayland fallback. Folder selection uses the desktop portal, with Zenity fallback. A Linux desktop with OpenGL support and a file-picker portal or Zenity is required. The game’s regular Arial-compatible font (the SIL OFL version supplied by Proton), the Ember Caravan background, music and the runtime are embedded; the package includes font and dependency notices. `--game /path/to/folder` selects a directory explicitly. Windows downloads include the native patcher. Interactive Windows desktop validation is still pending.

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

Run `./build.sh` from the checkout root on x86_64 Linux or WSL2 to build both platforms and flavors. The [separate installer commands](../README.md#build-the-installers-separately) run in the same Nix shell. The Windows target is `x86_64-pc-windows-gnu`. Each installer ZIP carries both executables, its embedded mod and the applicable notices.

The public tests run with synthetic fixtures. The [private installer verifier](../docs/BUILD.md#private-installer-verification) uses your verified original executable in disposable directories.

The window has a fixed layout and follows desktop DPI scaling. It may briefly grow taller to show a message, but cannot be resized by dragging its edges. It adjusts while open when desktop scaling changes. Wayland follows the monitors occupied by the window; X11 follows the desktop-wide Xft.dpi setting (X11 does not expose the same per-window monitor scale). Windows handles per-monitor DPI-change notifications, but interactive Windows DPI testing remains pending.
