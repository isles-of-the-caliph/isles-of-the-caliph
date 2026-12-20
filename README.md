# Isles of the Caliph

An unofficial mouse-look and WASD mod for *Islands of the Caliph*. Version **0.1.24-alpha** supports **game 1.3.4, Steam build 20356265**. It adds free movement, clickable menus and per-save settings. Press **F6** in a loaded game to configure them. The [player guide](README.txt) covers controls, save handling, updating and removal.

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
| Linux patcher with Steam library detection, folder browsing and a status indicator | Find a Proton installation across Steam libraries and see whether it needs patching, repair or removal before changing any files. |
| Verified installation, integrity checks and restoration | Detect unsupported or changed files before patching, keep a verified original backup and let players remove the mod while retaining their saves. |

## Downloads

GitHub provides release builds for both operating systems. For the F6 Debug Trips page, build the debug flavor locally. Both operating systems use the same 32-bit Windows game mod. On Linux, Steam runs the game under Proton and the installer runs natively.

| Download | Linux x86_64 | Windows x86_64 |
| --- | --- | --- |
| `isles-installer` | Native graphical patcher and command-line installer, both with the mod embedded | Native graphical patcher and command-line installer, both with the mod embedded |
| `isles-mod` | Shared Windows game mod payload | Same game mod payload |

**Install one download.** Close the game, extract the installer ZIP, and open the enclosed `isles-installer` folder. Run `./isles-patcher` on Linux or `isles-patcher.exe` on Windows, select the game directory and choose **Patch Game**. To use the Windows CLI, run the following in PowerShell from the extracted folder, substituting your Steam game path.

```powershell
.\isles-installer.exe install "C:\Program Files (x86)\Steam\steamapps\common\Islands of the Caliph"
```

Launch the game through Steam. Use `check` to verify or `restore` to remove the mod. Keep the installer's original-file backup. For a Python installation, copy the contents of the extracted `isles-of-the-caliph/` folder into the matching source checkout and run `python3 tools/install_runtime.py install "/path/to/game"` from that checkout. The [installer guide](installer/README.md) gives usage and recovery details. Linux/Proton is the gameplay-tested platform. Native Windows gameplay still needs hands-on validation.

## Build all downloads

To build on GitHub without installing Nix locally, open a pull request. You can also select **Actions → Build, test and package → Run workflow** once the workflow is on the default branch. After the native checks pass, download `downloads-release` from the workflow run. It contains the four release ZIPs.

From the checkout root on **x86_64 Linux or x86_64 WSL2**, run:

```sh
./build.sh
```

Install Nix on the build host first. The script enters the locked development shell and enables flakes for this invocation. On the first build, Nix downloads the toolchains and Cargo downloads the locked installer dependencies. The build uses repository files and needs no game installation.

The default writes **eight ZIPs and eight SHA-256 sidecars** under `dist/`: mod and installer for Linux and Windows, each in release and debug. Each installer ZIP contains both the GUI and CLI with the matching payload embedded in each executable. Use `./build.sh release` or `./build.sh debug` to produce the four downloads for one flavor. Each flavor builds its mod once before either installer.

## Build the mod separately

For individual build or test commands, enter the same development environment from the checkout root:

```sh
nix --extra-experimental-features 'nix-command flakes' develop
python3 tools/build_runtime.py
python3 tools/package_release.py --platform linux
python3 tools/package_release.py --platform windows
```

The pinned compiler produces the i586 game payload in `build/runtime/`. The two platform-labelled mod ZIPs for a flavor have identical contents. Add `--debug` to each Python command for the debug flavor.

## Build the installers separately

After building the desired mod in the Nix shell, run:

```sh
python3 tools/build_installer.py linux --prebuilt-runtime --gui --test
python3 tools/build_installer.py windows --prebuilt-runtime --gui
```

The Windows build uses the shell’s MinGW-w64 compiler, libraries and import-library tools. Both installers embed `core.bin`, `patches.json`, `native-patches.json` and `introduction.txt`. Add `--debug` to both installer commands when using a debug payload. Complete one flavor before switching because `build/runtime/` is shared.

## Tests and GitHub releases

Pull requests and manual runs use the same locked shell to compile the release flavor. Fresh Linux and Windows runners execute the packaged GUI version check and CLI checks. Windows also executes the cross-compiled Rust test programs. The Linux jobs run the C reference, Rust parity, compiled runtime and synthetic scenery tests. Both Windows and Linux run the mod’s save-profile and progression code against a synthetic character, exercise the native installer, check ZIP contents, run the packaged CLI and confirm that both installers reject an unsupported dummy executable without modifying it. All inputs to those checks come from the repository or are generated during the run.

The full installation test requires a privately owned original `RPG_001.exe`. The following verifier compares the native and Python installers in disposable directories, including a repeat install, restore and checks for untouched save markers. Replace the example path with your verified original executable. The example uses a release installer, so rebuild the release payload first if your last build was debug. To verify debug instead, use `tools/build_runtime.py --debug` and the installer in the `debug/` directory. Playtesting also requires a licensed game.

```sh
python3 tools/build_runtime.py
python3 tools/verify_rust_install.py \
  installer/target/x86_64-unknown-linux-gnu/release/isles-installer \
  /path/to/vanilla/RPG_001.exe
```

Publish a GitHub release with a numeric tag of the form `vX.Y.Z`, for example `v0.1.24` for this alpha build. You can mark it as a prerelease in GitHub. Pushing a tag alone does not publish a release. After the tagged build passes, Actions attaches four ZIPs, one mod and one installer for each operating system. The public filenames contain the tag, platform and flavor. The installer reports the version compiled from the tagged source. The workflow adds assets to the published release, which requires editable release assets. Build details are in [the developer guide](docs/BUILD.md).

## Credits and license

**manghi** helped develop the idea, initiated the project and produced the mod. ChatGPT wrote the code under manghi’s direction.

The [MIT license](LICENSE) covers the project's original code. The original game belongs to its rights holders and each player supplies their own copy. The patcher includes an OFL-licensed font, a generated background and an original soundtrack. Their notices are in [installer/assets](installer/assets). The vendored windowing library retains its [upstream licenses and modification notes](installer/vendor/miniquad-ply/ISLES-PATCHES.md). Native downloads include dependency notices. The [artwork notes](docs/ARTWORK.md) describe the in-game menu background.
