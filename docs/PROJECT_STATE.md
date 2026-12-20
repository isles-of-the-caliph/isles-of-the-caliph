# Project state

## 0.1.24-alpha — Patcher naming and enclosing ZIP folders

The native GUI binary and its version output are now `isles-patcher` (`.exe` on Windows). Source, comments, documentation, help text and package tools use patcher terminology. Installer ZIPs enclose all executables and notices in `isles-installer/`; GUI-only ZIPs use `isles-patcher/`. Mod ZIPs retain their existing `isles-of-the-caliph/` root. Destination-OS download checks now validate and execute binaries from the nested directory. CI uses these same packagers and checks.

Validation: all 24 fixture packaging combinations passed (Linux/Windows, CLI/GUI/bundle, release/debug, and CI/local layouts), including executable permissions and local checksums. The host-toolchain Linux release runtime and both native binaries rebuilt successfully. Twelve installer tests plus the private disposable install/repair/restore roundtrip passed. Actual Linux CI-format mod and installer ZIPs passed the destination download checks, including nested extraction, embedded payload/artwork, executable names/version output and unknown-game rejection. No tracked files retain the previous GUI name. Nix is unavailable locally; the Nix build and Windows execution remain CI checks. The real game and saves were not changed; nothing was published.

## 0.1.23-alpha — F6 menu background

Fresh installs and upgrades supply the floral F6 panel when the game folder has no override. The patcher, CLI and mod-only installer preserve existing images. Restore removes only a matching installer-owned copy.

Local Linux release and debug builds passed the installer suites, disposable Rust/Python roundtrips, and packaged download checks. Both native executables contain the exact PNG. The platform-labelled mod archives matched within each flavor. Both Windows GNU configurations passed Cargo checks. Windows linking, execution and in-game display of this version await CI and playtesting.

## Public build workflow

CI builds four release ZIPs for x86_64 Linux and Windows. Each mod ZIP contains the shared runtime payload, menu image and license. Each installer ZIP contains the native GUI, CLI and notices. CI omits archive checksum manifests and sidecars. Local builds still support both flavors and full Python mod packages. Windows builds use MinGW-w64. CI tests the packaged executables on their destination OS before uploading release assets.

Local verification used existing release binaries and payloads. The two CI mod ZIPs matched byte for byte, the Linux download checks and disposable installer roundtrip passed, and a dry run selected four ZIPs for upload. Hosted CI and native Windows execution of the revised workflow are pending. Native Windows visual and gameplay validation is still pending.

The migration was checked locally for workflow YAML, Bash and Python syntax, and source packaging from a clean copy. The source ZIP and checksum passed inspection. The first GitHub Actions run reached Windows installer packaging for both flavors and stopped while collecting notices for `winapi-x86_64-pc-windows-gnu` 0.4.0. The packager now uses the upstream MIT text from the locked `winapi` 0.3.9 crate for that dependency. Local release and debug packaging checks used fixture binaries and real Cargo metadata, and verified the notice and ZIP checksums. The source archive includes the notice. The private Linux installer roundtrip passed. End-to-end CI and native Windows execution remain pending.

A subsequent CI run reached the Linux patcher tests and stopped at startup because the dynamic loader could not locate `libasound.so.2`. The development shell now adds the pinned ALSA library directory to `LD_LIBRARY_PATH`. On Bazzite, the release patcher test binary resolved ALSA from an explicit search directory and passed both audio tests. Verification inside Nix remains pending in CI.

## 0.1.22-alpha — Linux build environment

The native Linux installer helper builds a fresh matching mod by default. The combined build and the installer matrix reuse an explicitly supplied payload. The GUI links to the installed ALSA runtime using the bindings in the locked crate.

On Bazzite, the release and debug helpers passed all 12 game-independent installer tests with the ALSA development package absent and ALSA pkg-config discovery disabled. Both combined builds, ZIP and checksum checks, and private disposable install/reinstall/restore checks passed. The patcher resolved the host's libasound.so.2. The local sandbox stopped the compiled i386 test fixture with SIGSYS. The Linux mod jobs in GitHub Actions run the i386 fixtures.

## 0.1.21-alpha — public builds

The Linux and Windows installers embed the corresponding release or debug mod. The Linux package includes the GUI and CLI. The Windows package includes the native CLI. Pull requests run game-independent tests. Published releases with a numeric vX.Y.Z tag build that revision and attach both flavors for both platforms. Licensed-game verification stays local. See [README.md](../README.md) for commands and outputs.

## October 13, 2026

## Live desktop and monitor scaling — October 14, 2026

The patcher adjusts while open. X11 listens for root-resource updates and reads the live Xft.dpi value rather than Xlib's connection-time cache. It updates rendering/input scale and equal fixed-size hints together. X11 has a desktop-wide scale; it cannot infer independent per-monitor desktop preferences from physical monitor dimensions.

Native Wayland is now preferred on Wayland desktops. Surface enter/leave and output scale notifications select the highest buffer scale among occupied outputs; removed outputs are discarded. EGL buffers, renderer resize events and pointer conversion use the updated scale. Fractional desktop scales use the compositor's integer buffer scale and resampling. Background dragging delegates to the compositor using the press serial; its consumed button release is cleared in the UI, with controls suppressed during that release. X11 dragging remains available on the fallback backend.

Windows now opts into per-monitor DPI awareness and handles WM_DPICHANGED, updating rendering/input scale and applying the supplied monitor rectangle. This Windows path is implemented but runtime validation remains paused. The GUI reapplies its exact logical width/normal-or-message height after a scale change and keeps manual resizing disabled.

Validation: Linux release build, strict Clippy, ten unit tests and private disposable installer roundtrip pass. A single X11 process transitions through 100%, 125%, 200%, 150% and back to 100% in both compact and message layouts; fixed min/max constraints, rejection of external resizing and scaled patch/remove clicks pass. An isolated two-output wlroots compositor verifies live 100%, 200%, 150%, 100% changes, real 640×323 / 1280×646 buffer sizes, and return to 100% after removing the high-DPI output. Native Wayland protocol captures also verify a background drag requests a compositor move and produces surface enter/leave notifications across two KWin outputs. No game files or saves were changed. Updated source and GUI archives are local only.

## Fixed-size, desktop-scaled patcher — October 14, 2026

The patcher is no longer user-resizable. It retains a 640 × 288 logical layout and changes its own height to 323 for messages, with equal minimum/maximum window constraints updated for each size. The embedded font, artwork, controls and input coordinates scale together. X11/XWayland uses Xft.dpi; Windows uses the existing system-DPI API; native Wayland retains compositor buffer scaling. X11/Windows scaling is detected at launch, so reopen after changing it. Per-monitor Windows changes are not implemented.

A source-vendored miniquad-ply 0.4.8 patch fixes initial X11/Windows pixel dimensions, X11 size hints, and native Wayland fixed-size/application resize handling. It also fixes the unavailable-X11 fallback and guards against stale Wayland configure sizes. See installer/vendor/miniquad-ply/ISLES-PATCHES.md. Vendor source and licenses are listed explicitly in installer/vendor-files.txt and included in the source archive.

Validation: release build, strict Clippy, ten unit tests and the private disposable status roundtrip pass. Openbox/Xvfb tests at 100%, 125%, 150% and 200% verify normal/expanded dimensions, equal min/max hints and rejection of external resize attempts. Scaled patch/remove clicks restore the exact original at 150%. Native Wayland starts in an isolated nested KWin compositor and sends matching fixed-size constraints for both heights; its 200% test could not be completed because the isolated display-settings helper stalled. Windows GUI runtime validation remains paused. No live game or save changes; local archives rebuilt and audited.

## Game-matching installer font — October 14, 2026

Replaced both Noto fonts with the regular Arial-compatible font shipped by Proton, matching the game menu family. The unchanged font file declares Google/Red Hat copyright and SIL OFL 1.1; its license is bundled. All installer text, including both centered title lines, uses this one embedded font. Source packaging explicitly allows only GameArial-Regular.ttf. Release build, strict Clippy and formatting pass. Rendered layout was inspected; an isolated disposable GUI roundtrip verified patch/remove, automatic outside-change detection and Q exit. Game files and saves were untouched. Linux GUI/source archives and preview regenerated locally.

## Optional looping music and static title — October 14, 2026

The native patcher embeds the approved Ember Tide second draft (84 BPM, 16 bars) with a Mute checkbox above Browse. Mute is checked on every launch. Unchecking starts the indefinitely repeating track; checking pauses it and unchecking resumes. Rodio/CPAL audio is initialized on a worker only after explicit unmute; failures return the checkbox to muted and display a nonfatal message. All checkbox hit area is excluded from window dragging. The title is static in this build, completing the previously source-only wave removal.

The mastered endpoint is 2,194,286 stereo frames at 48 kHz. The decoder's padded OGG tail is trimmed before the cached sample source repeats, avoiding accumulated pauses or timing drift. The asset is the approved second draft byte-for-byte. Source/release allowlists include the named OGG and music notes; newly required third-party license texts and upstream source locations are included in dependency notices. ALSA development files and pkg-config are needed to build the GUI; ordinary desktop ALSA/PipeWire/PulseAudio handles playback.

Validation: Linux release build, formatting, strict Clippy, ten unit tests and the private disposable status roundtrip pass. Isolated GUI testing verifies checked/silent startup, unmute, continuous output across the loop boundary, mute/pause, resume, checked relaunch, patch/remove roundtrip and Q exit. Captured output repeats after 45.715 seconds with correlation 0.99994; 48 seconds of continuous playback were checked without dropouts. An unavailable audio backend returns to checked Mute with a readable error while keeping the GUI usable. No real game files or saves were changed. Linux GUI and allowlisted source archives were regenerated and audited locally; nothing published.


## Static patcher title — source only

Removed the title's per-letter wave transforms, animation clock and obsolete timing tests. ISLES OF THE and CALIPH now render as ordinary static text with the existing fonts, centering and spacing. Formatting and source inspection only; no compilation, installer rebuild or repackaging was performed, as requested. Existing binaries, previews and distribution archives still represent the animated build until a future rebuild.

## Ember Caravan patcher theme — October 14, 2026

Applied the user's selected mock theme to the native patcher: generated text-free pixel-art coastal fortresses and sunset sea, copper/burgundy buttons, sandstone text and carved control borders. The title and all controls remain live; the 640 × 288 layout, two-second traveling crest/five-second pause, Q shortcut, folder selection, status checks and X11/XWayland dragging are retained. The embedded backdrop uses nearest filtering and three vertical slices so expansion for messages preserves the header and bottom border. The window now permits resizing so the desktop honors temporary message height instead of clipping warnings against the bottom border. The source allowlist includes only the named background and artwork provenance, not the exploration mockups. The GUI archive includes ARTWORK.txt; there are no external image dependencies.

Validation: release build, strict Clippy, ten unit tests and the private disposable status roundtrip pass. The themed GUI's wave/pause/repeat, patch/remove roundtrip, automatic outside-change detection, Q exit and Openbox-managed dragging/excluded controls were checked on isolated displays. Normal and expanded layouts were inspected. No real game files or saves were changed. Local GUI/source archives regenerated and checked; nothing published.

## Compact patcher revision — October 14, 2026

The native Linux patcher now uses a 640 × 288 window with centered title lines, shorter status/directory/action boxes, and one status-driven Patch Game / Remove Patch button. The installer/edition subtitle, permanent backup helper paragraph, Refresh button and old keyboard controls are removed. Q is the sole keyboard shortcut; Quit and Browse remain mouse controls. Automatic status checks still run every eight seconds, including changes made outside the patcher. Operation failures and path-persistence warnings remain visible in the status panel. Mixed-font title centering uses measured native text widths to avoid a Ply layout offset. The follow-up layout puts status, patch/remove and Quit in one row below the directory; Browse and Quit are both 100 pixels wide with 8-pixel gaps. Game version text now reads GAME v1.3.4. Routine verification prose has been removed and the retained mod version label moved beneath CALIPH. Both title lines now use per-letter Ply transform markup: a single raised crest rolls left to right over two seconds, each letter rising and settling during its own 0.55-second pulse, then five seconds at rest. X11/XWayland window dragging starts anywhere except buttons (even disabled) and the directory box. A GUI-thread-owned Xlib connection reads root pointer coordinates to avoid feedback from moving the window; the existing Miniquad API moves it. Native Wayland fallback still lacks movement support. Progress, actionable status details and errors temporarily expand the window by 35 pixels; no permanent message space remains. Dynamic paths/messages escape rich-text metacharacters.

Validation: strict Clippy and formatting pass, eight unit tests and the private disposable status roundtrip pass. Isolated Xvfb interaction verified the same button installs then restores the exact original executable, an outside install is detected automatically and can then be removed, old shortcuts do nothing, and Q exits. Rendered original/patched/automatically-refreshed layouts were inspected. Frame captures verified the traveling crest during initial and repeated waves and identical title pixels during the five-second pause. Two timing tests verify increasing letter-peak times, individual settling and the complete pause interval. Dragging tests passed on bare Xvfb and with Openbox decorations, including title/status movement and exclusion of the directory box and disabled buttons. The real installation and saves were untouched. Linux GUI and allowlisted source archives were regenerated; nothing published.

## Native Linux GUI and Rust installer — October 14, 2026

Added the separate `installer/` Cargo package: reusable Rust install/check/restore backend, `isles-installer` CLI, and the native Linux `isles-patcher` GUI built with Ply 1.1.1. The GUI uses original dark blue/brass geometric styling and embedded Noto fonts, with no audio feature. It shows verified patch status, detects normal/Flatpak Steam and extra libraries, remembers a custom native-dialog folder selection, and exposes Patch/Unpatch/Refresh. Running-game and file-integrity guards disable unsafe operations. Worker threads keep rendering responsive; closing is deferred during an operation.

The shared backend preserves Python installer byte output and metadata compatibility, verified original backups, native fallback extraction, introduction repair, atomic file replacement and rollback. It never embeds proprietary game data. All game-write tests used disposable folders; the user's real executable, module and saves were untouched.

Validation: eight unit tests plus the private status lifecycle test pass; Linux GUI/CLI Clippy with warnings denied and formatting pass. The Rust/Python verifier passes exact executable/module/text parity, repeated install, cross-installer restore, corruption rejection, missing-runtime repair, Unicode paths and unchanged save/profile markers. Actual GUI button/keyboard Patch and Unpatch tests pass on an isolated Xvfb display, restoring the original hash; the native Zenity folder picker selects and remembers a custom directory. Screenshots were visually reviewed. Automatic real Steam detection was checked read-only. The extracted allowlisted source rebuilds the runtime and GUI.

Build: `python3 tools/build_runtime.py`, then `cargo build --manifest-path installer/Cargo.toml --features gui --bin isles-patcher --target x86_64-unknown-linux-gnu --release --locked`. The binary is under `installer/target/x86_64-unknown-linux-gnu/release/`. `python3 tools/package_installer.py linux --gui` creates the standalone GUI ZIP and checksum in `dist/`; source packaging includes the crate, lockfile, tests and licensed fonts. See `installer/README.md`.

Windows checking was paused at the user's request; current GUI work is Linux only. No installation into the real game, commit, push or publication was performed. The user requested saving all work and shutting down after completion.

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

See README.md for the current release workflow. `native-integration.txt` preserves historical implementation evidence; this document supersedes its older sizes, hashes and pending-status statements.

## Standalone repository migration validation

The copied src/ and tests/ files match the final Steam-side development source byte for byte. The new repository passed all15 suites, compiled runtime checks and private installer roundtrip. Documentation links and archive allowlists/checksums were checked. An extracted source ZIP rebuilt an identical core; an extracted release ZIP passed install/check/restore in a disposable game directory. New local ZIPs were generated under dist/ for this verification, not published. No game files or saves were changed by the migration.

Validated local toolchain: Python3.14.7, GCC16.2.1, GNU ld2.46.1-1.fc44. This records one working environment, not a pinned reproducibility contract. Git was preserved without making a commit or changing remotes.

Clippy cleanup: core and loader pass all-target Clippy with warnings denied, and formatting passes. All 30 reference/Rust suites and compiled runtime/resource-hook fixtures pass after cleanup. Bounds checks and callback handling were simplified, unsafe API contracts documented, and redundant casts/returns removed. Existing local distribution archives and their installer results describe the preceding Rust-port snapshot; archives were not regenerated for this cleanup.


## Windows GUI validation paused (2026-10-14)

User will provide a Windows PC later and requested pausing further testing. Source changes are saved, but this work is not fully validated or packaged. Windows GUI cross-compiles and strict all-target Windows Clippy passed. Under isolated Proton Wine, the GUI rendered and patched/restored a disposable vanilla copy. Synthetic WM_DPICHANGED probes passed 96/120/144/192/120/96 DPI after fixing fractional-scale framebuffer truncation. These are synthetic backend checks, not evidence of real Windows monitor notifications. Background dragging did not move the window in the Wine smoke test and remains unresolved. Do not claim monitor movement or live Windows desktop scaling verified.

Current changes include Windows Steam discovery/path persistence, per-monitor-v2 awareness, DPI-aware border sizing, exact framebuffer sizing, Windows drag requests, and installer/examples/windows_dpi_probe.rs. The probe references a PowerShell monitor test that has not yet been created; source packaging still needs an explicit examples allowlist, and Windows GUI packaging is still rejected by package_installer.py. No final Windows GUI release was packaged. Temporary cross-toolchain and Wine runners are under /tmp/isles-mingw, /tmp/isles-run-wine.py, and /tmp/isles-windows-smoke.py; they may not survive restart. Continue with an actual Windows machine and mixed-DPI monitors before declaring completion. No live game files or saves were changed.

## Inventory and message log update (2026-10-15)

Fixed the engine's sticky Unicode flag during native message-history copies and
the Options history clear. ANSI copies now clear the old encoding flag before
str_cpy; Unicode STRING sources restore it normally. Self-copies retain flags.
This addresses corrupt suffixes such as the ghoul-claw pickup screenshot.

src/inventory.rs draws bottom-right quantities for native stackable categories
54/59/20, and gray/green/blue borders for shoddy/fair/exceptional equipment. Other
items have white borders. Equipment field 6 is value, not stack quantity. A trailing
space disambiguates single-digit ANSI labels; persistent per-slot buffers keep
text alive until the engine submits the frame. Stack-local text caused glyph
corruption and a live crash, caught and corrected before installation.
Z and the clickable Auto Sort button perform a stable quest/weapons/armor/
consumables/other/empty ordering. All ten fields of each of 36 records are
preserved, with equipment and selection references/cached positions remapped.
Sorting is gated against trading, item transactions, loading, menus and lost focus.

Validation: 15 C suites, 16 Rust suites, compiled runtime/resource-hook regression
tests, fmt and strict Clippy passed. Private installer roundtrip passed. Live
Proton validation uses an isolated game and copied saves on Xvfb, including visible
stack labels, borders and Z sorting. No direct process-memory writes were used.
Runtime core: 31,872 bytes; loader: 1,411 bytes. Full campaign and real Windows
validation remain outstanding.

Installed and integrity-checked in the Steam game directory. Final live check
confirmed readable quantities and full-record/equipment/selection preservation
after Z. Existing 70 normal save files remained byte-identical; a complete backup
is in ignored build/pre-inventory-update-saves/. The original session was closed
through the normal window-close request; no new manual save was made because
desktop key input did not reach it. Isolated test processes were closed. Runtime,
source and Linux GUI installer archives were rebuilt locally; nothing published.

## Equipped-outline sorting repair (2026-10-15)

Sorting now rebuilds native inventory buttons 39–42 after the icon/selection
refresh. The previous implementation remapped equipment slots and cached x/y
values, but persistent panel buttons retained the previous positions. This caused
the reported outlines at column 3, rows 4 and 6. Native pan_setbutton is called
with the same type, bitmap states and null callbacks as native equip/reset;
unequipped, out-of-range and empty references use the native invisible bitmap.
Grade borders remain independent.

Regression coverage models persistent marker positions, verifies both reported
old slots move to the newly sorted equipment, checks repeated sorting, and hides
absent/invalid/empty-slot equipment. All 15 C and 16 Rust suites, compiled runtime
and assembly fixtures, formatting and strict core/loader Clippy passed. Runtime
core is 32,192 bytes, loader 1,411 bytes.

Installation/check and private clean/repeat/restore verifier passed for this
repair. Normal saves were hash-verified unchanged after copied-save testing.
The isolated session launched the new module, but input/navigation did not yield
a reliable final visual check of the moved outlines; do not claim that passed.
The exact reported positions are covered by the persistent-button regression.
Isolated processes are closed; the Steam installation contains the repair.

## Trading inventory and desktop cursor repair (2026-10-15)

Trading now draws grade borders and stack counts for the backpack and merchant
stock. Z/Auto Sort sorts only the backpack. Merchant records and selection
(37–72, including the right-grid coordinates) are preserved. Sorting is blocked
while holding/moving items, entering quantities, or while the input panel is
still visible, including the native one-frame gap after number entry ends.
Existing dialogue/menu/loading/focus guards remain.

The controller calls the existing SetCursor import with NULL while the physical
pointer is within the focused client area. It retains/restores the prior cursor
on client exit or focus loss and reapplies hiding each frame after engine resets
or resolution changes. This is separate from the game-drawn UI pointer and does
not modify ShowCursor's display counter.

Validation: all 15 C and 16 Rust suites passed; compiled runtime/resource-hook
checks, formatting, strict core/loader Clippy, and the private installer roundtrip
passed. Regression fixtures cover merchant stock/selection preservation, both
item grids, quantity-panel gating, cursor focus/client exit, engine resets and
resizing. Core 32592 bytes; loader 1411 bytes. Installed with the game closed and
integrity-checked; normal save files remained unchanged. Live shop interaction
and fullscreen cursor behavior have not been visually verified for this update.
Runtime/source ZIPs rebuilt locally; GUI installer archive still carries the
previous build. Nothing published.

## 0.1.4-alpha — cursor visibility and dialog overlays (2026-10-15)

Replaces the ineffective per-frame SetCursor(NULL) workaround with balanced
ShowCursor ownership. On entering the focused client, decrement until hidden;
retain the number of decrements, make no further calls while staying inside,
and undo exactly those decrements on focus/client exit. Engine SetCursor calls
can change the shape without making it visible. Preserve an already-negative
counter. Verified existing import: 0x2639c. Game-drawn menu pointer is unchanged.

Inventory overlays now remain visible on uncovered cells while reading or
entering shop quantities. Cells intersecting the active dialog omit their added
border/count; sorting and its label are disabled until the dialog closes.
Logical bounds come from supported native assets: dialogue.png is 209x136 at
(398,32); dialogue_input.png alpha bounds are (215,112)..(424,248) in 640x360.
This intentionally suppresses the whole intersecting cell's decoration, not
partial border segments. Native icons and dialog rendering remain unchanged.

Version references in runtime UI, introduction, Cargo packages/lockfiles,
installer metadata, and packagers are 0.1.4-alpha. Historical versions and frozen
reference fixtures are preserved. Core 32704 bytes; loader 1411. Border drawing
uses a loop to remain below the unchanged 32768-byte core limit.

Validation: 15 C and 16 Rust suites, runtime/assembly fixtures, formatting,
strict core/loader Clippy and private installer roundtrip passed. Tests cover
cursor counter balance, repeated frames, engine shape resets, client exit,
focus changes, resizing, previously hidden cursors, both dialog types, and
restoration of decorations when dialogs close. Live fullscreen cursor behavior
and dialog appearance still need visual confirmation.

The optional GUI rebuild is blocked by missing ALSA development metadata
(alsa.pc). No 0.1.4 GUI binary/archive is represented as built; old GUI archives
remain historical. Runtime/source packages are the current patch deliverables.

Installed 0.1.4-alpha with the game closed; executable/module integrity and
installed version verified. All 70 normal save files were unchanged.

## 0.1.5-alpha — approach prompts and interaction-only R (2026-10-15)

The free-movement controller previously checked automatic interaction only after
collision/no movement, while successful movement cleared context. Sliding or
small forward steps could therefore clear a person's prompt without refreshing
it, with the bump cooldown delaying the next attempt. Forward movement now
refreshes the native interaction check immediately after movement clears stale
context; stationary blocked attempts retain the existing cooldown. Native reach,
cone/obstruction checks, dialogue dispatch and door approval remain unchanged.

R is no longer mapped to native attack/activate. It directly opens a world
interaction or advances available person context once per press, in both free
and native movement modes. Holding R suppresses the shared attack input even
if Activate is rebound to R or the mouse button is also held. Menu/focus/load,
health and sailing gates are preserved. Free-flight interaction remains blocked.
The native-mode path uses the same dispatch and existing use-down edge latch.

Shared UI gating and arrow-key dispatch were deduplicated to fit the unchanged
runtime budget. Core 32608 bytes, loader 1411. Regression fixtures cover moving
approaches during cooldown, restored person context, stationary throttling,
held use, native-mode R and focus recovery, and R suppression in attack binding.
The wall fixture stops simulating a door after its explicit door tests, since
moving approaches now legitimately invoke the world interaction callback.

All 15 C and 16 Rust suites, compiled runtime/resource hooks, formatting, strict
core/loader Clippy and private installation roundtrip passed. No live NPC approach
or R combat test has been claimed. Version labels, introduction, Cargo metadata,
installer metadata and package names are updated to 0.1.5-alpha. Optional GUI
binary rebuilding remains blocked by missing ALSA development metadata.

0.1.5-alpha runtime/source archives built and audited locally. Installation is
pending game closure; the running Steam game still uses the previous patch.

0.1.5-alpha installation completed after the user saved and closed the game.
Installed version and executable/module integrity verified; all 70 normal save
files remained unchanged. Live gameplay validation remains outstanding.

## 0.1.6-alpha — shorter door reach (2026-10-15)

Door interaction cutoff is now 4.5 world units (4608 fixed-point), one quarter
of the existing 18-unit ray. The native collision_checker trace-result hook at
0x13fa33 rejects type-2 door hits beyond this range before native door opening,
unlocking or map-transition side effects. People and all other target types
retain their existing range. Applies to automatic approach and explicit R use.

The hook preserves flags/ECX/EDX and replays the displaced result store. Rejected
doors return zero through the original epilogue at 0x14615b; near doors continue
the native routine normally. The six-byte patch has an original-byte hash guard.
No increase in the existing core/loader limits: core 32608, loader 1473 bytes.

Validation: actual compiled hook tests cover 0, 1, just below/at/above 4.5,
9 and 18 units, person/enemy/wall hits, null hits, both continuation paths,
return/store values and flags/register preservation. All 15 C and 16 Rust
suites, runtime/assembly tests, formatting, strict core/loader Clippy and private
installer roundtrip passed. Installed with game closed; version/module/executable
integrity verified and all 78 normal save files unchanged. Live door feel remains
for user confirmation. Runtime/source packages rebuilt locally; optional GUI
binary remains at its older version (ALSA development dependency unavailable).

## 0.1.7-alpha — non-door interaction reach (2026-10-15)

Confirmed before editing that the earlier prompt regression concerned movement
refresh/collision gating, not the distance constant; existing Rust movement tests
passed. Non-door entity interactions now have an 8-unit cutoff (8192 fixed-point).
Doors retain 4.5 units. The existing native trace-result gate, now named
interaction_reach, rejects distant targets before native interaction side effects.
Combat traces, the search cone and moving/stationary approach scheduling are
unchanged. No-hit handling and original register/flag preservation remain intact.

Compiled hook tests cover both sides of and exactly at 4.5 and 8 units for doors,
people, enemies and walls. The movement fixture now crosses from outside to
inside interaction reach during the existing bump cooldown and verifies context
appears and refreshes on successive moving frames. All 15 C and 16 Rust suites,
compiled runtime/assembly tests, formatting, strict core/loader Clippy and private
installer roundtrip passed. This verifies the old collision-only/cooldown bug
is not restored; it is not a claim of live testing every NPC collision shape.
Core 32608 bytes; loader 1480. Version references updated to 0.1.7-alpha.

Installed with the game closed; installed version and executable/module integrity
verified. Normal saves remained unchanged. Runtime/source packages rebuilt
locally; the optional GUI binary still represents its older version. Live feel
at the shorter reach remains for user confirmation.

## 0.1.8-alpha — lever approach latch (2026-10-15)

Player interaction with native type-22 switches now toggles once per approach.
Each lever rearms only after the player's horizontal Euclidean distance from
its stored position reaches 16 units (16384 fixed-point), including diagonal
movement. Looking away, releasing R, or repeated approach checks cannot rearm it.
Independent nearby levers retain independent latches. A bounded 32-entry cache
never evicts still-near latches; if saturated, further switches wait for space.
Latch entries store coordinates, avoiding dereferences of stale entity pointers.
They clear on new/load events, missing player and level-loading frames. Session
state only: no save format changes.

Patch 0x14567b reroutes only collision_checker's operate_switch call through
event 10 (caller-frame entity at +0xd68). Latch before native invocation to block
reentrant checks during native animation/yields. Other scripted switch calls
remain unchanged. Missing-module fallback tail-calls native operate_switch.
The new native call patch retains an exact original-byte hash guard.

Unused UTF-16 string padding in native Options was trimmed, preserving all six
English/German strings and using inferred array strides. This keeps core/loader
inside existing limits: core 32688 bytes, loader 1510. Version metadata/UI and
packagers updated to 0.1.8-alpha. Optional GUI binary is still an older build;
its rebuild remains blocked by missing ALSA development metadata.

Validation: all 15 C and 17 Rust suites, compiled runtime/assembly hooks,
formatting, strict core/loader Clippy and private installer roundtrip passed.
Tests cover repeated/reentrant calls, just under/exactly 16, diagonal distance,
lever-relative distance, multiple nearby levers, load/reset/missing-player state,
large coordinate differences, actual native event argument routing and loader
fallback. Live lever behavior remains unverified. User requested shutdown after
completion; install/integrity/save checks must finish before shutting down.

Installed 0.1.8-alpha with the game closed; installed version and executable/
module integrity verified. All 84 normal save files unchanged. Runtime/source
archives rebuilt locally. Shutdown is authorized after final package checks.

## 0.1.9-alpha — manual R lever override (2026-10-16; staged)

User confirmed the 0.1.8 lever fix works and requested a manual R override.
A fresh R press now permits one native lever operation despite an active approach
latch. Consume the override before invoking native code so reentrant calls and
animation yields cannot toggle twice. Keep the lever latched afterward, avoiding
an automatic toggle-back. Held R does not repeat; the permit expires next frame
if no lever was used. Existing focus/menu/range/controller gates still control
whether interaction occurs. Automatic activation retains the 16-unit rearm rule.

Added regression coverage for repeated fresh R presses without moving, held R,
reentrancy, keeping automatic activation latched after manual use, unused-press
expiry, reset behavior and subsequent distance rearming. All 15 C and 17 Rust
suites, compiled runtime/assembly fixtures, formatting, strict core/loader Clippy
and disposable installer roundtrip passed. UTF-16 Options labels are packed
without unused per-language padding; text content is unchanged. Core 32744 bytes,
loader 1510 bytes, within unchanged limits but with little headroom remaining.

Version labels, introduction, installer metadata and packagers use 0.1.9-alpha.
Runtime/source archives built locally. NOT installed into the Steam game:
user requested that their game remain running and has additional changes coming.
No game-close or shutdown action is authorized for this ongoing work. The prior
shutdown request was fulfilled on October 15 and is not applicable again.
Optional GUI binary remains an older build; live R override validation pending.

## 0.1.10-alpha — local map mouse drag (2026-10-16; staged)

Hold mouse 1 inside the local map to pan in the drag direction; release stops.
Mouse In Menus must be enabled. Keyboard panning stays native; static atlas
pages retain native controls. A fresh press is required after focus loss, leaving
the map area, resizing, or reopening the map. No click is forwarded as Enter.
Coordinates use the existing 640x360 UI scaling. Drag deltas are consumed once
on the current native player frame, never through a cached frame pointer.

Native evidence: player routine creates map_target at 0x1f19da and stores it
at frame+0x2c. Keyboard panning (0x1923e9) changes target+16/+20; its caller
updates the camera destination at frame+0x20/+0x24. Drag updates those same
fields, with negative X / positive Y deltas, 1600 fixed-point per logical pixel
(1000 world units across the 640-pixel, 90-degree local map). Character position,
map target Z and save formats are unchanged. Missing target, closed map and
level loading discard pending movement. No new native instruction patch.

To fit the unchanged runtime budget, share controller key/panel helpers and
native audio tune calls instead of inlining; loop over the three equivalent
ambient sound handles. Audio calculations and English/German labels unchanged.
Core 32760 bytes; loader 1510 bytes. All 15 C and 17 Rust suites and compiled
runtime/assembly fixtures pass, including drag direction, release, repeat-free
consumption, keyboard coexistence, 2x resolution, focus, resize, close/reopen,
border exit, loading and atlas exclusion. Live drag feel remains unverified.

Cumulative with the staged 0.1.9 manual R lever override. NOT installed; Steam
remains 0.1.8. User explicitly requested their game remain running and has more
changes coming. Do not close the game or shut down. Optional GUI binary remains
an older build (ALSA development dependency unavailable).

0.1.10 final checks: formatting, strict core/loader Clippy and disposable
install/reinstall/check/restore passed. Runtime/source ZIPs built and audited
for checksums and proprietary-data exclusions. Steam installation untouched.

## 0.1.11-alpha — debug-only city travel (2026-10-16; staged)

Explicit `--debug` runtime builds add F6 > Debug Trips with eight destinations:
Sadaqah Town, City of Shifa, Port Tahara, Pirates Cove, City of Ihsan,
City of Sih'ra, Tauheed City and Al-Hadid. Enter or a fresh click requests travel;
Left/Right do not trigger it. Travel closes the menu and is deferred to the end
of a current player callback. Pending travel is consumed before native calls
and cleared on lifecycle resets. Blocked while loading, dead, flying or boating.
Uses native clear_monsters/new_level and verified type-10 char_start marker 1
in every destination; non_door=1 prevents an extra forward step on arrival.
Native new_level preserves the game's world-save/transition sequence.
No quest flags or save format changes. Live city arrival remains unverified.

Production defaults exclude the module, city labels and fifth page at compile
time. Debug header marker DBG1 at bytes 48–51 supports explicit package flavor
checks; debug ZIP has a -debug suffix. Native installer has a compile-time guard
against embedding debug cores. Python installation metadata records flavor.

Compacted shortcut offsets/labels and enemy labels; all 55 shortcut IDs, labels
and offsets match the C reference. Options ASCII labels expand once into stable
UTF-16 storage, retaining identical translations. Shared small helpers keep the
unchanged budgets: production core 32036 bytes, debug core 32752, loader 1510.

Validation: 15 C and 17 Rust regression suites, dedicated debug menu/travel
fixture (all eight destinations, marker writes, call ordering and failure
guards), production/debug compiled runtime and assembly fixtures, formatting
and strict core/debug/loader Clippy passed. Debug runtime checks Enter-only
activation, flight/boat rejection and null-frame deferral. Disposable installer
roundtrip passed for both flavors. Production has no debug UI/destination strings;
packaging rejects mismatched flags. Runtime debug/production and source ZIPs
staged locally, not published. build/runtime currently contains the debug core.

Cumulative with 0.1.9 manual R lever override and 0.1.10 map dragging. NOT
installed: Steam remains 0.1.8. Do not close the user's game or shut down.
Optional GUI executable remains older (ALSA development dependency unavailable).

0.1.11-alpha debug installation (2026-10-16): user explicitly requested install.
Host process check confirmed RPG_001/wineserver were not running. Staged payload
matched the checksummed debug archive. Installed to the Steam game using
install_runtime.py; executable/module integrity check passed, metadata reports
0.1.11-alpha/debug, and installed module retains DBG1. This supersedes the
staged-only status above, including the lever override and map dragging.
No game launch or live travel test performed; no shutdown.

## 0.1.12-alpha — equipped borders and inventory hover (2026-10-17; staged)

Equipped helm, armor, weapon and shield slots now show the same quality palette
as bag items. References are resolved each frame so sorting/equipping never
leaves stale borders; invalid/empty references draw nothing. Native equipment
buttons 43..46 are at (364,31), (364,72), (487,31), (487,72), verified in native
inventory rendering at 0x168184..0x168e97. Decorations skip dialog overlap and
are not drawn over merchant stock during trading.

Hover previously covered only the left grid, excluded the last pixel of each
cell, and missed stationary entry or returning from dialogs/focus loss. It now
covers all pixels of both bag and merchant grids and refreshes selection when
inventory becomes active again. Stationary normal frames preserve keyboard
selection. Dialogue/quantity panels own input; hovering cannot call the native
selection routine through them (that routine clears dialogue visibility).

No save format or runtime limit changes. Smaller field tables and shared
inventory functions retain the existing key bit order and equipment references;
debug destination labels only lose unused trailing padding. Production core
32068 bytes, debug core 32752 bytes, loader 1510 bytes.

Validation: 15 C/17 Rust suites, dedicated debug travel test, production/debug
compiled runtime and resource-hook fixtures, formatting and strict core/debug/
loader Clippy passed. New tests cover all equipment positions and grade colors,
invalid/empty equipment, modal overlap, cell seams, stationary reopen, keyboard
coexistence, quantity/dialog return, merchant slots 37..72, outside-grid clicks,
2x resolution and focus regain. Disposable debug install/restore passed. No live
hover validation yet. User was asked to save/close the running game before
installation; do not replace a running module, close their game or shut down.

0.1.12-alpha debug installed (2026-10-17): host process recheck confirmed the
game had closed. Installed with the canonical Python runtime installer; integrity
check passed and installed metadata/DBG1 marker confirm 0.1.12-alpha debug.
This supersedes staged-only status above. Runtime/source ZIP checksums and
proprietary-data exclusions verified. No game launch, shutdown or save edits.


## 0.1.13-alpha debug scenery experiment — installed 2026-10-17

Separate source: `private/flora-depth-0.1.13/isles-of-the-caliph` in the canonical
repository. Stable 0.1.12-alpha rollback preserved. Thirty depth models and a
scenery-only camera-facing suppression patch installed, with exact asset/runtime
rollback. Automated geometry/native rotation/regression/installer checks pass.
Proton startup verified against copied saves; in-world visuals and performance
remain unverified because synthetic keyboard input was ignored. Test process
closed, normal save hashes unchanged. See `docs/FLORA_EXPERIMENT.md` for build,
restore instructions, scope and limitations. No shutdown or public release.


## 0.1.14-alpha debug scenery texture repair — installed 2026-10-17

Separate experiment source: `private/flora-depth-0.1.14/isles-of-the-caliph`.
Canonical stable source remains 0.1.12-alpha; do not overwrite it with this experiment.
The 0.1.13 single-point UVs and transparent original sprite textures caused poor layered
rendering. All 30 scenery models now use locally generated opaque RGB BMP atlases and
nondegenerate UV rectangles centered within padded color tiles. Geometry, bounds,
fixed orientation and gameplay behavior remain as in the experiment.

The user loaded the isolated copied-save test and confirmed that the layered effect
was gone on the revised tree/rock samples. All 30 models pass format, geometry,
nondegenerate UV, opaque texture/mip and bounds checks. C/Rust regression suites,
compiled debug runtime fixtures, native rotation tests, disposable install/restore,
repeat restore, unknown-edit rejection and save-retention checks passed. Core32752,
loader1510 bytes. Full-world destruction, collision and performance remain unverified.

Installed executable/module/models/atlases match the final stage; metadata is debug
0.1.14-alpha. Normal save hashes are unchanged. Only the task-owned isolated test
process was closed. No shutdown. Stable 0.1.12 rollback hashes remain verified.

Rollback is ordered: use this version's `tools/install_flora.py restore GAME_DIR`
to restore 0.1.13 from `isles-flora-depth-0.1.14-backup`; then use the retained
0.1.13 source's restore tool to return to 0.1.12 from `isles-flora-depth-backup`.
Both source snapshots and the canonical stable backup remain retained. The ordinary
runtime installer must not be used to partially remove the scenery experiment.
The allowlisted 0.1.14 source ZIP contains no generated game models/textures,
executable/module, decoded scripts or saves. Nothing published.


## 0.1.15-alpha debug closed scenery solids — installed 2026-10-17

Experiment source: `private/flora-depth-0.1.15/isles-of-the-caliph`; canonical stable
source stays at 0.1.12. Replaced independent pixel-depth extrusion with a connected
loft of elliptical horizontal silhouette envelopes, bridged empty rows and closed
end caps. Transparent artwork no longer cuts through the mesh. Opaque padded color
atlases sample original colors, filling absent source colors from nearby opaque
pixels. This deliberately fills branch/foliage gaps and is a coarse reconstruction,
not hand-authored naturalistic geometry. Original pivots/bounds, fixed orientation
and native gameplay patches are retained. Maximum 3072 triangles/model.

All 30 serialized meshes pass exact-position welded edge pairing/orientation,
connectedness, vertex-link manifoldness and Euler-characteristic-two checks,
plus positive volume, winding, UV, opacity and bounds checks. The topology test
rejects the prior 0.1.14 tree. Synthetic holes, separated rows, thin silhouettes,
single pixels, missing faces, duplicate faces and reversed faces are covered.
C/Rust gameplay, debug runtime, native rotation and temporary install/restore checks
pass. Core32752/loader1510 bytes. Offline mesh previews were inspected; this version
has not been visually verified in-game. Collision/destruction/performance remain
unverified in-world. No game was launched or closed during this patch.

Installed 0.1.15 debug hashes and metadata match staging. Saves unchanged. All
three rollback backups verified. Restore 0.1.15 to 0.1.14 with this source's
install_flora.py, then 0.1.14 to 0.1.13 and 0.1.13 to stable 0.1.12 with their
retained source tools, in that order. Source snapshots and packages remain local;
no proprietary generated assets in the source archive, no publication or shutdown.


## 0.1.16-alpha debug native face-orientation fix — installed 2026-10-17

Source: `private/flora-depth-0.1.16/isles-of-the-caliph`. User reported seeing the
hollow inside of the 0.1.15 solids, not merely dents in their outline. Inspection
of native barrel.mdl and Sand_Pillar_001.mdl found negative signed volume in raw
MDL7 XYZ coordinates, with stored normals aligned to each triangle's cross product.
The generated meshes had positive volume: previous tests incorrectly enforced a
right-handed convention rather than the game's native solid-asset convention.
Double-sided original scenery was an inadequate orientation reference.

Reverse each generated triangle before computing its normals. Geometry positions,
closed topology, colors, bounds and camera-facing suppression are unchanged.
The test now independently checks native solid assets, requires the matching
negative signed volume and aligned normals, and rejects the 0.1.15 rock. All
30 models retain manifold, UV/opacity and bounds checks. Synthetic solid fixtures,
native rotation, C/Rust gameplay, debug runtime and disposable rollback tests pass.
Core32752/loader1510 bytes. Installed hashes/0.1.16 debug metadata verified; saves
and all rollback backups unchanged. No game process launched or closed. In-game
appearance of this revision has not yet been verified; do not claim visual success.

This source's restore tool returns 0.1.16 to 0.1.15 using the new version-specific
backup. Earlier tools restore successively to 0.1.14, 0.1.13 and stable 0.1.12.
Stable canonical source remains unchanged. Source-only local archive uses the
allowlist; no original/generated game assets, scripts or saves distributed.
No publication or shutdown.


## 0.1.17-alpha debug three-model appearance preview — staged 2026-10-17

Source: `private/flora-depth-0.1.17/isles-of-the-caliph`. User requested one tree,
one rock and one flower before broader rollout. Only tree_001.mdl, rock_001.mdl
and the grass_002.mdl flower patch are changed. The ordinary Steam installation
remains 0.1.16; canonical stable source remains 0.1.12. Do not roll out all models
without visual review and user approval.

Tree/rock retain every original 0.1.16 vertex position. Full source-resolution
color detail wraps around both half-circumferences, baked into padded per-triangle
RGB texture patches. Near-black sprite outlines and transparent areas use nearby
colored texels to prevent smeared dark side bands. Added fixed surface-space grain
varies brightness by at most six percent; it does not animate. No shader hooks.
Flower patch replaces the rounded blob with five blooms, each made of a closed
stem, two solid leaves, five solid petals and a center: 45 individually closed
parts. Original model bounds retained. Deliberately stylized flowers, not exact
reconstruction of the sprite's individual petal shapes.

Final stage: build/three-model-preview-wrapped. build_flora.py now calls the
preview-only generator flora_preview.py, which explicitly limits staging to
three models. Normal assets/rollback and saves remain unchanged. Separate engine
copy and copied saves live alongside the source under the 0.1.17 private root.
Offline review image: ../appearance-preview.png. A review game was launched from
the separate engine-test folder; in-world visual success is not claimed.

Checks passed: exactly three model scope, native face convention, per-part closed
manifold topology/orientation, UV and opaque detailed atlas checks, bounds, native
rotation, synthetic solid edge cases, temporary installer/rollback and all C/Rust
and debug runtime regressions. Max3360 triangles/model; core32752/loader1510 bytes.
Tree/rock vertex positions compare equal to installed 0.1.16. Normal root game-file
and save hashes compare unchanged. Preview has not been applied to the normal game.
Source archive excludes generated art/models, game executables/module and saves.

Read-only live verification: the task-owned preview process loaded the exact
0.1.17 core and resolves save_dir to flora-depth-0.1.17/test-saves. No gameplay
input was injected. Preview left open for the user to inspect the copied save.


## 0.1.18-alpha debug full scenery appearance rollout — installed 2026-10-17

The user approved extending the 0.1.17 samples to the remaining trees, rocks,
flowers, corn and similar scenery. Source: private/flora-depth-0.1.18/isles-of-the-caliph.
Canonical stable source remains 0.1.12. The normal Steam installation is now
0.1.18 debug (upgraded from 0.1.16; 0.1.17 was only a separate review copy).

All 30 previous scenery models receive the approved detailed wrapped textures
and fixed +/-6% surface grain. Corn is added, giving 31 models and 31 atlases.
Non-herb geometry is byte-position-equal to 0.1.16. The approved 45-part flower
patch is retained. Both grass variants use 21 closed individual blades rooted at
the original base; occupied artwork height determines their height. Ripe corn
has four stalks with separate leaves, ears and tassels (44 closed parts). Corn's
prefix now bypasses camera-facing rotation in the same guarded native block.
Original bounds and native script behavior beyond that rotation are retained.
Ground tiles, ore/quest rocks and unrelated models remain excluded.

Validation: all 31 meshes pass coverage, original bounds, native winding, closed
per-part manifold/volume, opaque UV/atlas and per-face detail checks. The inherited
100-color palette threshold incorrectly rejected two intentionally low-color dead
trees; it is replaced by checking that over70% of polygon patches actually contain
surface variation. C/Rust gameplay, debug runtime, actual 32-bit rotation (including
corn), synthetic solid cases and disposable exact/repeated rollback tests pass.
Max3360 triangles/model; core32752/loader1510 bytes. Offline grass/corn previews
inspected. Full rollout has not been visually/performance-tested in-game.

Installed file hashes and debug metadata verified. Normal saves unchanged; all
prior rollback backups verified. New isles-flora-depth-0.1.18-backup restores the
exact prior 0.1.16 normal installation with this source's restore tool. Then older
0.1.16/0.1.15/0.1.14/0.1.13 tools restore successively to stable 0.1.12. The separate
0.1.17 preview source/assets remain available. No game launched or closed during
this rollout, no shutdown and no publication. Source archive uses the allowlist
and excludes original/generated game assets, module/executable and saves.


## 0.1.19-alpha debug fixed original-art sprite stars — installed 2026-10-17

User preferred the original art/theme over solid reconstructed models and requested
copies of each 2D image in a fixed star arrangement. Source:
private/flora-depth-0.1.19/isles-of-the-caliph. All 31 scenery models now contain
four double-sided upright planes at 0/45/90/135 degrees (eight spokes seen from
above), 16 triangles each, with full 0..1 image UVs. Models directly reference
original texture files including alpha, without baked color/noise or reconstructed
petals/stalks. Original bounds and pivot retained; card widths fit the original
collision envelope. Existing scenery/corn camera-pan suppression remains intact.

New generator tools/flora_star.py reads original pre-experiment models from the
stable backup, with the corn original from the 0.1.18 backup. Existing variants
retain corresponding original tree/grass textures and native model swaps. Ground
tiles, ore/quest rocks and unrelated model classes remain excluded. No changes
to native interactions, harvesting or save fields. Old generated atlases are now
unreferenced and are retained for exact rollback rather than deleted.

Checks: all31 models verified for 4 double-sided cards, UV coverage, original
texture hashes, opposite face normals, original bounds and horizontal angular
coverage. Native rotation fixture, temporary exact/repeated install/restore and
C/Rust gameplay/debug runtime checks pass. Core32752/loader1510 bytes. Offline
alpha-tested render inspected; live appearance/performance not yet checked.
Installed models/executable/module/metadata match staging. Original textures and
normal saves unchanged; all prior backups verified. No game launched or closed.

The new isles-flora-depth-0.1.19-backup restores the exact prior 0.1.18 installation
using this source's tools/install_flora.py restore. Earlier source/rollback chain
remains intact through stable 0.1.12. Source-only archive excludes generated models,
original artwork, game executable/module and saves. Nothing published; no shutdown.


## 0.1.20-alpha — normal scenery option integrated, installed 2026-10-17

Canonical source now contains the normal toggle implementation (the separate
0.1.13–0.1.19 experimental snapshots remain intact). F6 / Environment adds
**Flora Faces Player**, On by default including existing profiles. Off selects
four double-sided original-art planes at 0/45/90/135 degrees and freezes pan.
Switching On restores the original mesh and camera-facing behavior immediately
on the next face_player update. Feature bit128 means fixed flora, keeping old
profiles default-On; validation accepts that bit without changing defaults or
the 84-byte profile format. Restore Defaults resets it to On.

Normal Python and Rust installers generate both model sets locally from owned
assets. Original named meshes are unchanged. Separate `$` filenames preserve
five native skin variants without overwriting original tree models; `@` suffixes
identify stars while preserving native filename-prefix dispatch. Three legacy
experiment variant aliases remain supported. 36 normal/variant names plus36
stars are tracked by hashes, backed up, checked, and restored transactionally.
Native script guards cover the pan block, prefix data and five appearance-only
model variants; native visibility/interaction logic outside that block remains.

Small menu/table storage optimizations keep the debug core32760, production
core32072 and loader1510 bytes within unchanged limits. Shortcut-table padding
is removed (internal only, saved IDs unchanged); menu labels are packed;
number formatting uses a bounded backwards buffer. F6 text and version are
0.1.20. No mouse-refocus work resumed and no game process was launched/closed.

Validation: C/Rust gameplay/parity, profile persistence of bit128, F6 label and
keyboard/mouse row selection, debug travel and both runtime flavors pass.
Compiled 32-bit scenery fixtures cover repeated On/Off transitions, unchanged
frames, texture-variant names, camera/event gating, and unrelated entities.
Synthetic mesh checks cover original geometry/bounds, full UVs and opposite
faces. Python/Rust installers produce byte-identical assets/runtime, and pass
repeat install, exact restore, cross-installer upgrades and tamper rejection.
Disposable migration using actual owner assets returns exactly to0.1.19 on
repeated rollback. In-game appearance, switching and performance remain
unverified; automated fixtures do not substitute for a loaded-world check.

Normal Steam installation is0.1.20 debug, preserving developer trips. Installed
executable/module and all72 managed model hashes verified. All28 original named
scenery meshes match original backups byte-for-byte. All90 normal save/config
file hashes unchanged. Exact pre-patch rollback is in the game directory at
`isles-before-0.1.20-backup`; use `tools/migrate_flora.py GAME --restore` with the
game closed. All prior backups are retained. Normal installer restore removes
the mod and returns original scenery; it is distinct from exact0.1.19 rollback.

No commits, publication or shutdown. Source/current runtime packages contain
mod-owned code only; generated/original game assets, executable, assembled
module and saves are excluded.

Optional GUI binary rebuilding remains blocked by the already-missing ALSA
development metadata. Its source/version is updated, but no 0.1.20 GUI binary
archive is delivered. The normal runtime and native CLI installer are built
and verified independently. Existing older GUI binaries are unchanged.
