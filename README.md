# Isles of the Caliph

An unofficial mouse-look and WASD mod for *Islands of the Caliph*. Version **0.1.21-alpha** supports **game 1.3.4, Steam build 20356265**. It adds free movement, clickable menus and per-save settings. Press **F6** in a loaded game to configure them. The [player guide](README.txt) covers controls, save handling, updating and removal.

## Features and changes

| Feature or change | Why it was added |
| --- | --- |
| WASD and mouse look on foot, with adjustable sensitivity, pitch, inversion and speed | Walk, strafe and turn continuously while exploring. Switch free movement off for the original grid controls. |
| Left-click to attack or use, right-click to block, and a dedicated **R** interaction key | Keep combat on the mouse and talk to someone or open a door without swinging a weapon. Levers trigger once per approach so they stay in the chosen position. Press **R** again to operate one from the same spot. |
| Clickable menus and inventory, drag-to-pan local maps, and **F8** cursor release | Use the pointer for buying items and navigating maps. F8 and Alt-Tab let you return to the desktop when the game captures the mouse. |
| Stack counts, equipment-quality borders and backpack auto-sort (**Z**) | See quantities and compare gear at a glance. Sorting keeps equipped items in place and leaves merchant stock in its original order. |
| **Save And Apply** for display settings, immediate volume adjustments and a message-log encoding fix | Try window, scan-line and audio settings during play, and read messages that previously displayed garbled characters. |
| **F6** settings and per-character profiles | Keep controls, unlocks and penalties with the character that earned them. Save-as carries that character’s profile to the new slot. |
| Rebindable flight and lighting shortcuts, time-of-day controls and minimap placement | Reach a viewpoint, inspect a dark area or change the sun’s position. The default minimap placement hides duplicate geometry from the world view. |
| **Flora Faces Player** toggle | Choose between the original camera-facing scenery and plants and rocks that keep their orientation as you circle them. The installer generates the alternate models from the player’s own game files. |
| Optional HP, stamina and silver boosts, plus **Cleanse Ailments** | Recover from a setback with a visible cost. Each successful use normally adds one minute of half-speed movement, capped at 15 minutes. The timer advances during active play. |
| Enemy spawning after a credited defeat, and god mode after an ending recorded by the mod | Revisit encounters you have already beaten and experiment after finishing the game. Each character earns its own unlocks. |
| **Debug Trips** in debug builds | Jump to the arrival point of any of eight cities to test a change without replaying the route. |
| Linux launcher with Steam library detection, folder browsing and a status indicator | Find a Proton installation across Steam libraries and see whether it needs patching, repair or removal before changing any files. |
| Verified installation, integrity checks and restoration | Detect unsupported or changed files before patching, keep a verified original backup and let players remove the mod while retaining their saves. |

## Downloads

Choose your operating system and **release** for normal play. **Debug** adds the F6 Debug Trips page for travel testing. Both operating systems use the same 32-bit Windows game mod. On Linux, Steam runs the game under Proton and the installer runs natively.

| Download | Linux x86_64 | Windows x86_64 |
| --- | --- | --- |
| `isles-installer` | Native graphical launcher and command-line installer, both with the mod embedded | Native command-line installer with the mod embedded |
| `isles-mod` | Shared mod payload and Python installer for the Proton game directory | Same payload and Python installer for the Windows game directory |

**Install one download.** Close the game and extract the installer ZIP. On Linux, run `./isles-launcher`, select the game directory and choose **Patch Game**. On Windows, run the following in PowerShell from the extracted folder, substituting your Steam game path.

```powershell
.\isles-installer.exe install "C:\Program Files (x86)\Steam\steamapps\common\Islands of the Caliph"
```

Launch the game through Steam. Use `check` to verify or `restore` to remove the mod. Keep the installer's original-file backup. The mod-only ZIP includes `tools/install_runtime.py` for players who prefer Python. The [installer guide](installer/README.md) gives usage and recovery details. Linux/Proton is the gameplay-tested platform. Native Windows gameplay still needs hands-on validation.

## Build the mod

Use an x86_64 Linux build host. Install Rust via rustup, Python 3.9+, GNU binutils and GCC with i386 support. On Ubuntu, the compiler packages are `gcc-multilib` and `binutils`. Run from the checkout root.

```sh
rustup show
python3 tools/build_runtime.py
python3 tools/package_release.py --platform linux
python3 tools/package_release.py --platform windows
```

The pinned Rust 1.99.0 toolchain builds the shared i586 payload in `build/runtime/`. The two platform-labelled mod ZIPs in `dist/` have identical contents. For the debug mod, add `--debug` to all three Python commands. Finish packaging one flavor before building another because they share an output directory.

## Build the installer

Start with the desired mod build. The native installer embeds four generated files from `build/runtime/` at compile time.

| Input | Purpose |
| --- | --- |
| `core.bin` | Compiled mod |
| `patches.json` and `native-patches.json` | Changes to apply to the supported game |
| `introduction.txt` | In-game introduction |

### Linux x86_64

The GUI uses ALSA for the launcher's optional music. To compile it, install `pkg-config` and `libasound2-dev` on Ubuntu, or `pkgconf-pkg-config` and `alsa-lib-devel` in a Fedora development environment. Run `pkg-config --modversion alsa` in the shell you will use to build.

On **Bazzite with the Freedesktop 26.08 SDK already installed**, you can use the SDK’s ALSA development files for a native build. If `pkg-config` reports that it cannot find `alsa.pc`, run these commands from the repository root in Bash. The linker directory exposes just the SDK's ALSA library to the host compiler.

```sh
sdk_lib="$(flatpak info --show-location org.freedesktop.Sdk//26.08)/files/lib/x86_64-linux-gnu"
mkdir -p build/alsa-link
ln -sfn "$sdk_lib/libasound.so" build/alsa-link/libasound.so
export PKG_CONFIG_PATH="$sdk_lib/pkgconfig${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}"
export LIBRARY_PATH="$PWD/build/alsa-link${LIBRARY_PATH:+:$LIBRARY_PATH}"
pkg-config --modversion alsa
```

Build and test the native GUI and CLI together in the same shell. Use a release mod for this example.

```sh
python3 tools/build_runtime.py
python3 tools/build_installer.py linux --gui --test
```

For the command-line executable alone, build the release mod above, then run the following. This build can run on a Linux host with no ALSA development package.

```sh
cargo build --manifest-path installer/Cargo.toml --target x86_64-unknown-linux-gnu --release --locked --bin isles-installer
```

### Windows x86_64

Use a Windows checkout of the same revision, with Python, rustup and Visual Studio C++ Build Tools including the Windows SDK. Copy the four generated files from the Linux build into `build/runtime/`, or download the matching `payload-release` or `payload-debug` artifact from Actions and extract its files there. Run in PowerShell.

```powershell
py -3 tools/build_installer.py windows --test
```

For debug installers, build the mod with `--debug` and pass `--debug` to the installer command. The installer checks the embedded flavor during compilation. Cargo compiles the host application in its release or debug profile. The game runtime uses size optimization in both flavors to fit the game's loader. Installer ZIPs and their SHA-256 files appear in `dist/`. Compiled executables are under `installer/target/<target>/<profile>/`.

To build both the mod and the native installer on Linux, run **`./build.sh release`** or **`./build.sh debug`** from a checkout. Each invocation prepares the two Linux downloads.

## Tests and GitHub releases

Pull requests and manual runs build both flavors. The Linux jobs run the C reference, Rust parity, compiled runtime and synthetic scenery tests. Both Windows and Linux run the mod’s save-profile and progression code against a synthetic character, exercise the native installer, check ZIP contents and checksums, run the packaged CLI and confirm that both installers reject an unsupported dummy executable without modifying it. All inputs to those checks come from the repository or are generated during the run.

The full installation test requires a privately owned original `RPG_001.exe`. The following verifier compares the native and Python installers in disposable directories, including a repeat install, restore and checks for untouched save markers. Replace the example path with your verified original executable. The example uses a release installer, so rebuild the release payload first if your last build was debug. To verify debug instead, use `tools/build_runtime.py --debug` and the installer in the `debug/` directory. Playtesting also requires a licensed game.

```sh
python3 tools/build_runtime.py
python3 tools/verify_rust_install.py \
  installer/target/x86_64-unknown-linux-gnu/release/isles-installer \
  /path/to/vanilla/RPG_001.exe
```

Publish a GitHub release with a numeric tag of the form `vX.Y.Z`, for example `v0.1.21` for this alpha build. You can mark it as a prerelease in GitHub. Pushing a tag alone does not publish a release. After the tagged build passes, Actions attaches eight ZIPs and eight matching SHA-256 files. The public filenames contain the tag, platform and flavor. The installer reports the version compiled from the tagged source. The workflow adds assets to the published release, which requires editable release assets. Build details are in [the developer guide](docs/BUILD.md).

## Credits and license

**manghi** helped develop the idea, initiated the project and produced the mod. ChatGPT wrote the code under manghi’s direction.

The [MIT license](LICENSE) covers the project's original code. The original game belongs to its rights holders and each player supplies their own copy. The launcher includes an OFL-licensed font, a generated background and an original soundtrack. Their notices are in [installer/assets](installer/assets). The vendored windowing library retains its [upstream licenses and modification notes](installer/vendor/miniquad-ply/ISLES-PATCHES.md). Native downloads include dependency notices. The [artwork notes](docs/ARTWORK.md) explain the separate local menu override.
