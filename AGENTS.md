# Development instructions

## Start here

Read `docs/PROJECT_STATE.md`, `docs/BUILD.md`, and `ai-docs/HANDOFF.md` before changing behavior. Read `README.txt` for player-facing rules. This repository is now the canonical source; the mod folder inside the Steam installation is an older development copy. Do not silently edit both trees.

User instructions in the active conversation take precedence. Work within the requested scope. Do not create agents, publish releases, push commits, or send external messages unless requested. Ordinary edits, local builds, tests, and disposable packaging checks do not need separate confirmation.

## Build and verification

Use `python3 tools/build_runtime.py` for the current Rust mod. Read `docs/RUST_PORT.md`; the pinned Rust target is i586-unknown-linux-gnu for x87 compatibility. Production code is src/*.rs; tests/reference holds frozen C fixtures, not current implementation. `tools/build.py build` and `tools/install.py` are legacy controller maintenance paths, not the current release workflow. Use `tools/install_runtime.py` for install/check/restore.

Run tests relevant to the change. Runtime changes normally require `tools/build.py test` (C oracle plus direct Rust/parity suites) and `tools/test_runtime.py` (Rust loader/core and assembly fixtures). Installer/packaging/text changes require installer roundtrip checks and package inspection. The roundtrip requires a private verified vanilla executable and runs in temporary directories. Never bundle that fixture.

Do not run build-producing commands concurrently: they share `build/runtime`. Compile errors, failed checks, and binary size assertions must be resolved before installation. Some sandbox environments block 32-bit test execution with SIGSYS; use an authorized host execution environment instead of weakening tests or declaring success.

## Runtime constraints

Engine values are usually signed 22.10 fixed point; main_volume and music_volume are floats. Verify each field's representation and each function's calling convention. Native script offsets are specific to the supported build. Preserve hash guards, register/flag behavior, relocation rules, loader fallback and size limits. Current loader budget is1536 bytes and mod core must be less than32768 bytes.

Never transplant a guessed offset, stale PID, or old temporary hook into a live game. Engine API calls must execute on the game thread. Native sound tuning with volume0 means unchanged; positive fixed-point unit1 produces mixer silence.

Preserve gameplay rules in `docs/PROJECT_STATE.md`. Keep native movement, interaction, collision, input capture and save lifecycle regressions intact. Prefer focused changes over broad rewrites.

## UI and text

Use regular-weight native Options styling, readable text inside the menu background, and current page labels. No bold text. Skip hidden/non-actionable rows in navigation and hit testing. Keep the version footer clear of help/notice text and the decorative border.

Edit the introduction in `assets/introduction.txt`; rebuild before installing. Never insert semicolons into a native text field. Preserve the number/order of unrelated game strings, UTF-16 encoding and line endings. Keep legacy repair signatures independent of editable introduction wording. Test repeated installs for idempotence.

## Live tests and saves

Use a dedicated copied-save directory for automated gameplay tests. Record the normal save hashes and any pre-existing custom path before changing overrides. Verify the running process uses the copied path and current runtime before sending input. Coordinate idle time with the user if they are interacting. Close only the identified test process, restore the previous path configuration, and verify normal saves afterward. Never copy test saves back or overwrite user progress to match an old hash baseline.

A matching installed file does not prove the running game loaded it. Avoid replacing a module while the game is running. Read-only investigation can proceed without closing the game. Do not claim a live test passed based only on unit tests or ignored synthetic input.

## Distribution

For every future completed bug-fix or feature patch, increment the patch version before building/installing or packaging it (for example, 0.1.3-alpha -> 0.1.4-alpha). This is a user requirement, including local-only updates. Use one new version per delivered patch, not per file edit or test rebuild. Keep Cargo manifests/lockfiles, runtime/UI labels, introduction, installer metadata, package filenames and current release documentation consistent. Preserve historical version references and compatibility/repair signatures. Record the changes and validation under the new version; never reuse a delivered version for a subsequent changed patch.

Keep proprietary executables, decoded scripts, extracted routines/assets, player saves, local recordings/screenshots, and assembled isles.bin out of source and release archives. The installer extracts its native fallback locally from the player's verified game. Use explicit package allowlists; audit changes to them.

Do not include the optional reference-derived floral artwork under the MIT license. The repository uses the native-art fallback; see `docs/ARTWORK.md`. Do not copy the parent Steam directory into Git. Never read unrelated credentials from the developer's home/code directories.

## Documentation and handoff

`docs/` contains human-facing build, architecture, state and release material. `ai-docs/` contains portable agent context and debugging guidance, not secrets or proprietary dumps. Update current state and validation when behavior changes. Treat historical integration notes as evidence, not authoritative current sizes/hashes. Distinguish implemented, installed, tested and published states. Report limitations and unresolved findings plainly.
