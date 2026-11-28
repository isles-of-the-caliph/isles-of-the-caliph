# Isles of the Caliph

An unofficial mouse-look and WASD mod for *Islands of the Caliph*. Version **0.1.21-alpha** supports **game 1.3.4, Steam build 20356265**. It adds free movement, clickable menus and per-save settings. Press **F6** in a loaded game to configure them. The [player guide](README.txt) covers controls, save handling, updating and removal.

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

**Linux x86_64.** Install `pkg-config` and the ALSA development package (`libasound2-dev` on Ubuntu or `alsa-lib-devel` on Fedora). The public bundle includes both the GUI and CLI.

```sh
python3 tools/build_installer.py linux --gui --test
```

**Windows x86_64.** Use a Windows checkout of the same revision, with Python, rustup and Visual Studio C++ Build Tools including the Windows SDK. Copy the four generated files from the Linux build into `build/runtime/`, or download the matching `payload-release` or `payload-debug` artifact from Actions and extract its files there. Run in PowerShell.

```powershell
py -3 tools/build_installer.py windows --test
```

For debug installers, build the mod with `--debug` and pass `--debug` to the installer command. The installer checks the embedded flavor during compilation. Cargo compiles the host application in its release or debug profile. The game runtime uses size optimization in both flavors to fit the game's loader. Installer ZIPs and their SHA-256 files appear in `dist/`. Compiled executables are under `installer/target/<target>/<profile>/`.

To build both the mod and the native installer on Linux, run **`./build.sh release`** or **`./build.sh debug`** from a checkout. Each invocation prepares the two Linux downloads.

## Tests and GitHub releases

Pull requests and manual runs build both flavors. The Linux jobs run the C reference, Rust parity, compiled runtime and synthetic scenery tests. The Windows and Linux jobs exercise the native installer, check ZIP contents and checksums, run the packaged CLI and confirm that both installers reject an unsupported dummy executable without modifying it. All inputs to those checks come from the repository or are generated during the run.

The full installation test requires a privately owned original `RPG_001.exe`. The following verifier compares the native and Python installers in disposable directories, including a repeat install, restore and checks for untouched save markers. Run it locally with the matching mod build and installer. Playtesting also requires a licensed game.

```sh
python3 tools/verify_rust_install.py \
  installer/target/x86_64-unknown-linux-gnu/release/isles-installer \
  /path/to/vanilla/RPG_001.exe
```

Publishing a GitHub release or prerelease triggers a fresh build of its tag. After the checks pass, Actions attaches eight ZIPs and their SHA-256 files, covering mod and installer, Linux and Windows, and release and debug. Use a tag matching the version in the source. The workflow adds assets to the published release, which requires editable release assets. Build details are in [the developer guide](docs/BUILD.md).

## Credits and license

**manghi** helped develop the idea, initiated the project and produced the mod. ChatGPT wrote the code under manghi’s direction.

The [MIT license](LICENSE) covers the project's original code. The original game belongs to its rights holders and each player supplies their own copy. The launcher includes an OFL-licensed font, a generated background and an original soundtrack. Their notices are in [installer/assets](installer/assets). The vendored windowing library retains its [upstream licenses and modification notes](installer/vendor/miniquad-ply/ISLES-PATCHES.md). Native downloads include dependency notices. The [artwork notes](docs/ARTWORK.md) explain the separate local menu override.
