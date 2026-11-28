# Current status — 0.1.20-alpha

The original-art sprite-star approach is integrated into the canonical normal
build as **Flora Faces Player** in F6 / Environment. On is the default native
billboard appearance; Off selects fixed four-plane sprite stars. The setting
is profile-bound. Both production and debug builds include it.

Original meshes retain their names and bytes. Optional models use an `@`
suffix before `.mdl`, so native filename-prefix dispatch still works. Five
scripted skin variants use distinct `$` names, avoiding changes to unrelated
original models with similar names. Legacy experimental grass/desert variant
names are also supported. Native dimensions, original textures/alpha and
face_player behavior outside the camera-pan block remain unchanged.

The earlier experiment history below is retained as historical evidence.
Use the normal installer after migration; see BUILD.md for migration and exact
0.1.19 rollback. Previous experimental backups remain intact.

---

# Scenery depth experiment — 0.1.13-alpha debug

Installed locally on 2026-10-17. Not published. The canonical source tree remains
0.1.12-alpha; this experiment has its own complete source snapshot under
`private/flora-depth-0.1.13/isles-of-the-caliph`.

The stable runtime, debug/production packages and source archive are preserved in
`backups/0.1.12-alpha-debug-before-depth`, with a SHA-256 manifest. Installation
also saved the exact prior executable, module, original models, English menu
text and installation metadata in the game's `isles-flora-depth-backup` folder.

## Behavior

Thirty scenery models (trees, bushes, grass, cacti and ordinary rocks, including
native tree/grass skin variants) receive solid, faceted geometry generated locally
from the player's original textures. This is a blocky depth reconstruction, not
hand-authored naturalistic meshes. Source artwork is sampled at 32 pixels across;
depth follows the silhouette. Original pivots and bounding extents are retained.
No source textures or map placements are edited. Maximum 10,600 triangles/model.

A guarded native patch changes only the camera-pan part of `face_player` for the
converted model prefixes. The callback's remaining visibility/gameplay logic is
retained. NPCs, enemies, doors, boats, architecture, minimap icons, ground tiles
and ore/quest-rock models retain native rendering. Five native scenery skin
swaps now select the corresponding generated depth model. No new save fields.

## Validation and limits

- All C/Rust regressions and compiled debug runtime/resource-hook fixtures pass.
- The actual 32-bit native rotation block passes camera/event gating and model
  inclusion/exclusion checks. Runtime core 32752 bytes, loader 1510 bytes; budgets
  unchanged.
- All 30 meshes pass format, indices, finite UVs, outward triangle winding,
  positive volume and original AABB checks. Original MDL winding was also checked.
- Disposable install/exact restore/repeated restore pass, including rejection of
  independently changed files, removal of newly generated variants and retention
  of save files.
- Isolated Proton startup loaded the experimental runtime. Resolved save_dir
  pointed at copied saves. Automated Enter events were ignored, so no loaded-world
  rendering, collision, destruction-transition or performance result is claimed.
  The test process was closed; every normal save hash remained unchanged.
- Installed executable/module/models/metadata hashes match the staged experiment.
  The preview is an offline geometry render, not an in-game screenshot.

## Build and rollback

From the experiment source directory, build the debug runtime, then run
`tools/build_flora.py GAME_DIR NEW_STAGE_DIR`. This requires Pillow and the
supported game 1.3.4 assets plus its verified original executable backup.
Use `tools/test_flora.py GAME_DIR STAGE_DIR` for the private checks (32-bit host
execution required). Use `tools/install_flora.py install GAME_DIR --stage STAGE_DIR`
for the experiment, and `tools/install_flora.py restore GAME_DIR` to return to the
exact pre-experiment installation. Close the game first. Restore checks all files
before changing any and refuses to overwrite independent edits. It never copies
saves back. The prior installation metadata is restored as well.

Do not use the ordinary runtime installer to remove just part of this experiment:
its model changes need the dedicated restore operation. Do not package generated
models, copied textures, decoded scripts, executable, assembled module or test
saves into distributable archives. The source ZIP uses the existing allowlist.

The mouse refocus-offset investigation remains stopped at the user's request.
Do not shut down the computer or close a game session the user launched.
