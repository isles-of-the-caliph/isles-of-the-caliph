# Build, test, and install

Run commands from the repository root. Runtime building needs no game copy or downloaded engine SDK.

## Requirements

- Python 3.9 or newer, using the standard library.
- GCC/cc with `-m32` i686 support and GNU binutils (`as`, `ld`, `objcopy`, `objdump`, `nm`, `readelf`).
- x86 Linux capable of executing 32-bit binaries. Host C tests also need the normal C development headers/libraries.
- A supported user-owned game installation for installation and live testing; Linux/Proton is the tested platform.

The standalone i386 tests are freestanding. A sandbox can still reject their system calls (SIGSYS). Run them in an environment allowing 32-bit execution; this is distinct from a failing assertion. Do not assume a native Windows build workflow exists.

## Build and automated checks

```sh
python3 tools/build_runtime.py
python3 tools/build.py test
python3 tools/test_runtime.py
```

The last command rebuilds the runtime, then executes compiled fixtures. Run commands sequentially. The build emits `build/runtime/core.bin`, `loader.bin`, patch metadata, symbols and intermediate ELF files. `assets/introduction.txt` is validated and normalized into `build/runtime/introduction.txt`; blank content, semicolons and unsafe control characters are rejected. Paragraph breaks currently fold into spaces. The separate native introduction heading is blank.

A linker warning about an RWX segment is currently expected for this injected runtime; build assertions and tests must still pass. Core must fit below32768 bytes; loader must fit below1536 bytes. The October12 snapshot has a29660-byte core and1372-byte loader.

Current `build.py test` runs15 suites. `test_runtime.py` additionally exercises compiled relocation, loader fallback, resource hooks, input/controller behavior, settings, timer and UI actions. It does not replace live engine validation.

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
