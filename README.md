# Isles of the Caliph

An unofficial quality-of-life mod for **Islands of the Caliph**. Current development version: **0.1.20-alpha**. Supports Steam build **20356265**, game **1.3.4**. manghi initiated and produced the mod. ChatGPT wrote the code under manghi’s direction. The MIT license covers the project’s original code. Bundled dependencies and the launcher font retain their own licenses.

- [Player instructions](README.txt): installation, controls, features, saves, and removal.
- [Build and test](docs/BUILD.md): toolchain, commands, outputs, local installation.
- [Project state](docs/PROJECT_STATE.md): implemented behavior, validation, limits.
- [Architecture](docs/ARCHITECTURE.md): runtime, patching, persistence, and UI.
- [Artwork](docs/ARTWORK.md): optional local background and distribution boundaries.


The current runtime and loader are written in Rust. Original C implementations remain under `tests/reference/` for regression comparisons. A native Rust installer and Linux Ply GUI are available alongside the Python installer. See [native installer and GUI](installer/README.md).

Quick build on x86 Linux with the pinned Rust toolchain, Python 3.9+, GCC with 32-bit support, and GNU binutils:

```sh
rustup show
python3 tools/build.py test
python3 tools/test_runtime.py
python3 tools/package_release.py
python3 tools/package_source.py
```

`test_runtime.py` builds the current runtime before testing it. None of these commands installs into or launches the game. Installation needs a separately owned, supported game copy. Start with a GitHub prerelease; native Windows and full-campaign compatibility are not yet established.

Debug builds only: F6 includes a fifth page, Debug Trips. Select a city and
press Enter (or click it with Mouse In Menus enabled) to travel to its normal
arrival marker. Destinations: Sadaqah Town, City of Shifa, Port Tahara,
Pirates Cove, City of Ihsan, City of Sih'ra, Tauheed City and Al-Hadid.
Travel requires a living, loaded character on foot. Land and leave boats first.
Production builds omit this page and the travel implementation entirely.

