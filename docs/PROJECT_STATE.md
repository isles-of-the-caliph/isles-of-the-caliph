# Project state — October 13, 2026

## Camera wrapping correction

The first user gameplay test exposed a Rust-port precedence error in both yaw normalization sites: an unaligned-write conversion used `(yaw % 360) * 1024` instead of `yaw % (360 * 1024)`. This changed orientation even with zero mouse movement. Both expressions now preserve the original fixed-point modulus. The movement fixture covers stationary fractional headings, one-pixel motion in both directions, wraparound at zero/360 degrees, and successive idle frames. It passed against the C reference and failed against Rust before the fix; all 30 suites and runtime/resource-hook checks pass after it. Clippy for core/loader and formatting also pass. Core: 29528 bytes; loader: 1383 bytes.

Observation used only read-only process memory; no input was injected, and the running game, installed files and saves were untouched. The corrected local build awaits reinstall with the game closed and live verification. Existing distribution archives predate the fix.

## Rust rewrite

The current runtime and loader are Rust, with unchanged gameplay rules, schema-2 84-byte profiles, patch guards and assembly interfaces. Shared layouts and shortcut IDs are centralized. Python installation/build/package utilities remain. The original C is retained under tests/reference for parity checks and legacy builds.

Validation: 15 original C suites, 15 Rust suites (including 2,000 deterministic cross-language comparisons), compiled Rust loader/core/resource-hook fixtures, and disposable installer roundtrip pass. Core is 29528 bytes; loader is 1383 bytes. Extracted source builds identical runtime/loader/patch metadata; extracted release checksums and install/check/reinstall/restore pass. Local packages were regenerated and audited. The build now rejects absolute references in loaded sections before stripping relocation records. Rust 1.99.0 and its i586 target are pinned.

The user installed and tested the Rust port, reporting severe camera spinning. Read-only samples confirmed large yaw changes with tiny mouse deltas, and loaded code matched the build. The source fix described below is rebuilt but not installed or live-verified. Previous live findings further below describe the C snapshot only. Full-campaign and native Windows validation remain outstanding. No publication or Git commit was performed. See RUST_PORT.md.

## Baseline

Isles of the Caliph is an unofficial MIT-licensed code mod for Islands of the Caliph, Steam build20356265/game1.3.4. Development version0.1.3-alpha. The project has moved from in-place Steam development to this standalone repository. Current work now shifts to build reproducibility, GitHub distribution and release deployment. No new remote release has been published as part of the move.

## Implemented

- Free Movement combines free walking and mouse look. Off restores native cardinal movement and hides dependent controls. Mouse In Menus and Capture Cursor remain usable above it. Sensitivity, vertical look limit and speed are sliders.
- Mod Settings opens with F6 after loading a game or through native Options. Changes apply/persist immediately, Restore Defaults is available, and the last page/selection is remembered during the session.
- Pages are Movement, Environment, Cheats and Enemies. Native Options font is regular Arial at reference size15. Menu panel is552x220 at44,44 in640x360 logical coordinates. Version `v0.1.3 [Alpha]` appears at the lower right inside the border.
- Flight and lighting shortcuts are rebindable. The minimap's duplicate world geometry is moved below the world by default.
- Time control changes time of day only, starts at the current clock, and shows the forward hour offset modulo24. No simulated elapsed days.
- +1 HP, stamina and silver actions. Hold Enter to repeat with acceleration capped at two ticks/second. HP/stamina respect normal caps. Each successful boost adds60 gameplay seconds of half-speed movement, capped at15 minutes. No-op actions do not charge a penalty.
- Cleanse Ailments clears toxins, disease, hunger, fatigue, accumulated damage/status caches, and restores current/max energy. It preserves HP and unrelated resources, charging the same penalty for an actual cleanse. Cache-only repair has no penalty.
- Penalty timer shows time only above the health area, with black fill and game-style border, and hides when inactive. It pauses outside active gameplay.
- Enemy spawning unlocks per enemy type only after a new player-credited defeat recorded since installation. No guessing from old saves. Placement checks require suitable clear terrain; spawning is unavailable during sailing/loading.
- God mode unlocks after any completed ending observed with the mod installed. It supplies unlimited HP/stamina/silver behavior and clears penalties while retaining enemy unlock restrictions. Stored resource values stay finite.
- Mod settings/progression/penalty are stored per save in an84-byte Isles.dat, bound to the native save. Save-as carries state; new games start fresh. Missing/mismatched profiles start at defaults with unlocks locked.
- Native Options uses Save And Apply without restarting for display/scan-line changes. Language strings refresh. Music and gameplay volume now refresh active audio immediately, including independent mute/unmute; Save And Apply persists options.
- Introduction body comes from assets/introduction.txt at build time. User's short alpha welcome/backup text is installed without a separate QoL heading. An earlier semicolon-delimiter corruption is repaired, and repeat installs preserve unrelated strings.

## Validation recorded before migration

All15 unit suites, compiled runtime/controller/resource checks, installer roundtrip and installed integrity passed. Live copied-save checks include menu layout on all four pages, introduction wording/heading removal, repaired inventory stats, Options display/language apply, unchanged character state during apply, and resumed movement. User independently verified immediate audio changes; game-only audio capture measured zero output at mute and independent music/gameplay restoration.

Pre-port installed C snapshot (not replaced by this work): core29660 bytes, loader1372 bytes. Patched executable SHA256 `48ad50488c03687eb26c815c845abe851e721516310b47ecc677ad9bffab4812`. Locally assembled module SHA256 `70ce94539ad57d0809c5929242a0ddbb6aa6e46b4504a9a331dac0e17a2b8a4e`. These identify this local snapshot, not an already-published release, and may vary after rebuilding with another compiler.

Most recent isolated audio session was closed; custom path removed; production save hashes unchanged. Historical PIDs/temporary files are not reusable infrastructure.

## Known limits and remaining work

- Full campaign, every enemy subtype, all ending branches, sailing, scripted encounters and all map transitions need broader coverage.
- Native Windows runtime behavior and installation need validation. Current evidence is Linux/Proton.
- Native key rebinding was not fully verified during live Options testing.
- Both sound controls use0.1 steps. A reported0.2 jump reproduced as native key repeat on a0.4-second press for both rows; a0.2-second press produced0.1. Repeat behavior is unchanged.
- English mod UI/introduction; native Options action/status labels also handle German. Full mod localization is not implemented.
- Optional floral background is local-only and omitted from the repository/packages. Native game-owned UI textures are loaded from the player's game at runtime.
- Version strings are repeated in code, packagers, installer metadata, docs and introduction. Centralizing version/release metadata is a next-phase task.
- No CI, GitHub release automation, supported-platform matrix, or upgrade compatibility matrix has been established. Existing older ZIPs are not proof of current release contents.

See DISTRIBUTION.md for the release worklist. `native-integration.txt` preserves historical implementation evidence; this document supersedes its older sizes, hashes and pending-status statements.

## Standalone repository migration validation

The copied src/ and tests/ files match the final Steam-side development source byte for byte. The new repository passed all15 suites, compiled runtime checks and private installer roundtrip. Documentation links and archive allowlists/checksums were checked. An extracted source ZIP rebuilt an identical core; an extracted release ZIP passed install/check/restore in a disposable game directory. New local ZIPs were generated under dist/ for this verification, not published. No game files or saves were changed by the migration.

Validated local toolchain: Python3.14.7, GCC16.2.1, GNU ld2.46.1-1.fc44. This records one working environment, not a pinned reproducibility contract. Git was preserved without making a commit or changing remotes.

Clippy cleanup: core and loader pass all-target Clippy with warnings denied, and formatting passes. All 30 reference/Rust suites and compiled runtime/resource-hook fixtures pass after cleanup. Bounds checks and callback handling were simplified, unsafe API contracts documented, and redundant casts/returns removed. Existing local distribution archives and their installer results describe the preceding Rust-port snapshot; archives were not regenerated for this cleanup.
