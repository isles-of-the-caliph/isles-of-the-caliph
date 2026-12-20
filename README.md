# Isles of the Caliph

An unofficial mouse-look and WASD mod for *Islands of the Caliph*. Version **0.1.24-alpha** supports **game 1.3.4, Steam build 20356265**. Press **F6** in a loaded game to configure them. The [player guide](GUIDE.txt) covers controls, save handling, updating and removal.


## Features and changes

| Feature or change | Why it was added |
| --- | --- |
| WASD and mouse look on foot, with adjustable sensitivity, pitch, inversion and speed | The primary reason for this mod's existance. I would experience nausea while playing the game due to the fast pan motion. |
| Left-click to attack or use, right-click to block, and a dedicated **R** interaction key | Your right hand no longer rested on the keyboard. Mouse look requires attacking with your mouse-hand. |
| Clickable menus and inventory, drag-to-pan local maps, and **F8** cursor release | Warning: This is pretty buggy, but you can use the pointer for buying items and navigating maps. |
| Stack counts, equipment-quality borders and backpack auto-sort (**Z**) | Inspired by World of Warcraft. Displays quantities and compare gear at a glance. |
| **Save And Apply** for display settings, immediate volume adjustments and a message-log encoding fix | I did not like having to restart the game each time. |
| Rebindable flight and lighting shortcuts, time-of-day controls and minimap placement | This is a debug aid. You can still get stuck so no-clip helps. |
| **Flora Faces Player** toggle | A friend of mine requested this; I personally like the default style. Choose between the original camera-facing scenery and plants and rocks that keep their orientation as you circle them. The installer generates the alternate models from the player’s own game files. |
| Optional HP, stamina and silver boosts, plus **Cleanse Ailments** | Also needed during debugging. I kept this in with a penalty. |
| Enemy spawning after a credited defeat, and god mode after an ending recorded by the mod | Debug aid. Revisit encounters you have already beaten and experiment after finishing the game. Each character earns its own unlocks. I never tried god mode so YMMV. |
| **Debug Trips** in debug builds | Jump to the arrival point of any of eight cities. Requires a debug build of the patch. |

## Downloads

- `isles-patcher`: A native GUI that patches your local game with the mod.
- `isles-installer`: A CLI application that patches your local game with the mod. I used this during production.
- `isles-mod`: The patched mod files -- you can install this manually yourself.


## Installation

1. Close the game, extract the installer ZIP.
2. Open the enclosed `isles-installer` folder. 
3. Run `./isles-patcher` on Linux or `isles-patcher.exe` on Windows, select the game directory and choose **Patch Game**. 
4. To use the Windows CLI, run the following in PowerShell from the extracted folder, substituting your Steam game path.

```powershell
.\isles-installer.exe install "C:\Program Files (x86)\Steam\steamapps\common\Islands of the Caliph"
```

5. Launch the game through Steam as your normally would. 

In the `isles-installer` tool, use `check` to verify or `restore` to remove the mod. 

For a Python installation, copy the contents of the extracted `isles-of-the-caliph/` folder into the matching source checkout and run `python3 tools/install_runtime.py install "/path/to/game"` from that checkout. The [installer guide](installer/README.md) gives usage and recovery details. 

## Removal

Before removing the installed patch, realign your player to the movement grid and disable `Free Movement` in the mod menu. Move and pan using the original controls to verify your character isn't stuck. If you do not do this, your character may be temporarily stuck until you repatch and follow these steps.

## Build 

Install Nix on the build host first. 

```sh
./build.sh [release | debug]
```


--------------------------------

# LLM Build Guide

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

The [MIT license](LICENSE) covers the project's original code written by an LLM. 

The original game belongs to its rights holders and each player must have piad for a copy. 

The patcher includes an OFL-licensed font, a generated background and an original soundtrack. Their notices are in [installer/assets](installer/assets). The vendored windowing library retains its [upstream licenses and modification notes](installer/vendor/miniquad-ply/ISLES-PATCHES.md). Native downloads include dependency notices. The [artwork notes](docs/ARTWORK.md) describe the in-game menu background.
