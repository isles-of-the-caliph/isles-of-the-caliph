# Rust rewrite handoff — October 13, 2026

## Camera wrapping correction

The first user gameplay test exposed a Rust-port precedence error in both yaw normalization sites: an unaligned-write conversion used `(yaw % 360) * 1024` instead of `yaw % (360 * 1024)`. This changed orientation even with zero mouse movement. Both expressions now preserve the original fixed-point modulus. The movement fixture covers stationary fractional headings, one-pixel motion in both directions, wraparound at zero/360 degrees, and successive idle frames. It passed against the C reference and failed against Rust before the fix; all 30 suites and runtime/resource-hook checks pass after it. Clippy for core/loader and formatting also pass. Core: 29528 bytes; loader: 1383 bytes.

Observation used only read-only process memory; no input was injected, and the running game, installed files and saves were untouched. The corrected local build awaits reinstall with the game closed and live verification. Existing distribution archives predate the fix.

The user requested rewriting the canonical mod project in Rust while preserving functionality. Production runtime code is now src/*.rs and builds through tools/build_runtime.py. C implementations moved unchanged to tests/reference for baseline/parity tests and legacy tools. Assembly trampolines, installer safety checks, profile format, metadata and Python utilities are retained.

Read docs/RUST_PORT.md and docs/BUILD.md. Rust 1.99.0 / i586-unknown-linux-gnu are pinned. No dependencies beyond core; no translation tool is needed to build. The temporary migration toolchain is outside the repository; install the pinned toolchain normally on a new machine.

Do not change mutable state to exported no_mangle statics: this can introduce absolute GOT pointers. Keep jump tables disabled, the explicit unaligned engine access, Win32 stdcall declarations, x87 target and pre-strip relocation audit. Private profile/menu symbols are mapped for fixtures only. Tests must execute Rust implementations, not merely the C oracle.

Automated baseline, Rust, cross-language, compiled integration and disposable installer checks passed. Extracted source builds identical core/loader/patch metadata. Extracted release checksums and install/check/reinstall/restore passed. Local source/release ZIPs and checksums were regenerated and audited. The user's game and saves were not modified or launched. Prior live evidence below applies to the C version, not the Rust port. No commit, push or publication was requested or performed.

---

# Agent handoff — October12,2026

## Task transition

The user requested moving project state and build instructions into their code/isles-of-the-caliph repository, with AGENTS.md, docs/ and ai-docs/. The source was copied from the mod subtree of the Steam installation into the existing empty Git repository. Its Git directory was preserved. The next phase is build, distribution and deployment; no GitHub publication was requested during migration.

Treat this repository as canonical. The Steam-side mod source, old release archives, CODEX_HANDOFF.md, decoded game scripts and temporary debugging helpers remain local historical material. Do not use old scripts without inspecting their paths/PIDs/offsets. Do not modify the installed game just to make the repository build.

## Last completed behavior

Latest change refreshes music and gameplay gain immediately in native Options. Tests and measured game-only audio confirmed independent mute/unmute. The native0.1 increment is intact; an apparent0.2 jump came from the native key-repeat timing and is not fixed. Previous changes added a version footer, editable build-time introduction, removed its extra heading, repaired shifted inventory labels, and applied native Options without restarting.

## Important pitfalls

- A semicolon in a help string shifted later native labels; every reinstall accumulated another copy. help_text.py removes only exact historical suffixes, independently of current wording. Preserve idempotence tests.
- The real game loads a module once. Installed integrity does not validate an already-running session.
- Synthetic input can fail because of focus or can repeat because it is held too long. Observe before/after state rather than assuming delivery. UI hover can also overwrite keyboard selection.
- Native snd_tune with0 means no volume update, not mute. Existing audio channels need positive fixed-point unit1 for actual silence.
- Local floral UI screenshots do not represent the default redistributable background.
- Public release version remains0.1.3-alpha in several places despite accumulated local revisions. Fix version management before publishing.

## Next work

Follow docs/DISTRIBUTION.md. Start with canonical version metadata and a reproducible source-only build/test/package workflow. Keep proprietary integration tests separate from public CI. Preserve all user-approved gameplay rules documented in PROJECT_STATE.md. Do not claim full campaign or Windows support without evidence.

## Migration verification completed

All15 suites, compiled tests, private installer roundtrip, extracted source build equivalence, extracted release install/check/restore, documentation links and archive checksums/allowlists passed in the standalone repository. The working tree is populated but uncommitted. build/ and dist/ are generated and ignored. No publish/push or installed-game change occurred.
