ISLES OF THE CALIPH — 0.1.22-alpha
Unofficial quality-of-life mod for Islands of the Caliph.
MIT license applies to this mod's code only. Supply your own game copy.
Supports Steam build 20356265 / game 1.3.4. Developed and tested on Linux/Proton.

INSTALL WITH THE LINUX GUI
Extract the isles-installer Linux ZIP and run isles-launcher. It detects Steam
libraries, verifies patch status, and offers one Patch Game / Remove Patch button. Use
Browse to choose another game folder. Close the game before changing it.
No Python required. Mute starts checked; uncheck it to play the optional looping
Ember Tide chiptune. Saves and profiles are kept. See installer/README.md in source.

INSTALL A PYTHON RELEASE
Close the game. Extract the mod archive anywhere, then run:
  python3 tools/install_runtime.py install "/path/to/Islands of the Caliph"
Windows users can use "py -3" instead of "python3" and a Windows game path.
Python 3.9+ is required. No compiler, launch option, injector or resident process
is needed when installing a release archive. Native Windows has not been tested.
The installer verifies the exact supported game, backs up the original, patches
RPG_001.exe and creates isles.bin locally. It can upgrade the earlier controls
mod when its verified vanilla backup is available. Unknown modifications are
rejected. Keep isles-original-backup for restoration.

  python3 tools/install_runtime.py check "/path/to/Islands of the Caliph"
  python3 tools/install_runtime.py restore "/path/to/Islands of the Caliph"
Restore returns the executable to vanilla and restores the pre-install English
introduction unless independently edited. Saves and mod profiles are retained.
A missing/damaged module falls back to the previous controls implementation;
run the integrity check with the game closed. Move a changed isles.bin aside
before reinstalling; the installer refuses to overwrite unrecognized files.

USE
Interaction reach: doors 4.5 units; people and other non-door targets 8 units.
Levers toggle once per approach. Move at least 16 units away to rearm automatic
activation, or press R again to toggle manually without leaving. Hold/repeat
checks cannot toggle again until a fresh R press or a new approach.
Map: hold the left mouse button and drag inside the local map to pan. Release
to stop. Keyboard panning still works. Requires Mouse In Menus. Static world
atlas pages keep their native controls.
Inventory: stacks show their unit count at the bottom right when greater than one.
Press Z or click Auto Sort while inventory is open: quest items, weapons, armor,
consumables, then miscellaneous items. Equipped items stay equipped. Finish any
item move/quantity prompt first. Trading shows counts and borders on both grids;
Z/Auto Sort sorts your backpack only and keeps the merchant selection. Borders
show native equipment grade: gray = shoddy, green = fair, blue = exceptional;
other items use white. The message log now handles mixed text encodings correctly.
The desktop cursor is hidden over the focused game window; menus retain the
game pointer. Leaving the window or switching apps restores the desktop cursor.

The mod introduction body is authored in assets/introduction.txt (UTF-8).
Edit that file, then run python3 tools/build_runtime.py. The build validates it
and creates build/runtime/introduction.txt for the installer and release archive.
Line breaks are folded into spaces for the game's introduction panel. Semicolons,
empty text and control characters are rejected. The separate native heading is
blank. Reinstall after building to apply wording changes to the game.

The game's Options menu now offers Save And Apply instead of Save And Restart.
Use it to save and apply display size, window mode and scan-line opacity without
reloading your game. Music and Game Volume refresh active audio immediately as
you adjust them, including mute/unmute. Save And Apply saves those values for the
next launch. Language, difficulty and native controls retain their normal menu
behavior. Restart-required notices now point to Save And Apply.
This works from the title screen and during gameplay. Open Config File retains
the game's original behavior; external file edits are not watched automatically.

Load a save, then press F6, or open Mod Settings in the game's Options menu.
Up/Down selects a setting or action, skipping blank and informational rows. Left/Right adjusts values or changes page. Enter activates.
Mouse hover/click also works. Settings take effect immediately and save automatically;
F6/Escape closes without reverting changes. Restore Defaults resets settings and
shortcut bindings, preserving progression and penalties. Sensitivity, Vertical
Look Limit and Free Movement Speed are draggable sliders; Left/Right also adjusts them.
Movement, Environment, Cheats and Enemies are the four pages.
Settings and progression belong to the current save, not every character.

Default controls: WASD free movement, mouse look, left mouse attack/use,
R interact only (never attack),
right mouse/Space block, = flight, Page Up/Down vertical flight, - lighting.
F8 releases/restores mod controls. Alt-Tab releases Capture Cursor.
Free Movement controls both free walking and mouse look. Existing separate
settings are combined using the saved Free Movement choice.
Native grid movement uses cardinal headings when free movement is disabled.
Land before disabling free movement. Boats retain native controls.

Movement: Free Movement, sensitivity, inversion, pitch limit,
movement speed, mouse menu input and Capture Cursor. With Free Movement Off,
only its toggle, Mouse In Menus and Capture Cursor remain visible and selectable.
The menu remembers its page and selection when closed and reopened this session.
Environment: Flight Shortcut, Lighting Shortcut, minimap position and time of day.
Select a shortcut row with Enter or a click, then press its new key. Escape
cancels capture. The two shortcuts cannot share a key. Movement/combat keys,
Page Up/Down, arrows, Enter, Escape, F6 and F8 are reserved. Other letters,
digits, punctuation and function keys are available; existing native game
bindings are not automatically removed, so choose a key unused by your setup.
Both shortcuts are always available (flight still needs free movement).
The minimap is placed below the world by default to hide its duplicate geometry.
Time selection starts at the current game time and preserves minutes. Adjusting
the hour shows the forward offset (+X), wrapping at 24: one hour back is (+23).
Set Time Of Day changes the sun's phase only; it does not simulate elapsed days.

Cheats: +1 current HP, +1 stamina, +1 silver. HP/stamina stop at normal caps.
Cleanse Ailments removes all poison/toxin and disease combinations, hunger and
fatigue, clears pending poison/disease damage, and restores maximum/current
stamina to the normal 100. Lost HP is unchanged. Each successful cleanse adds
one minute to the same Movement Speed Penalty (15-minute cap); a fully healthy,
rested, full-energy character pays nothing. In god mode, cleansing has no penalty.
Cleanse also clears accumulated ailment damage, countdowns and cached status
overlays, and refreshes stamina modifiers. Use it again to repair leftovers from
an earlier cleanse; cache-only repairs add no penalty.
Cleanse is a single activation and does not repeat when Enter is held.
Hold Enter on a boost to repeat: one immediate use, a one-second delay, then
intervals of 900, 800, 700, 600 and finally 500 ms (two uses per second). Release,
selection changes and loss of focus reset repeat. No catch-up bursts occur.
Each successful use adds 60 gameplay seconds of Movement Speed Penalty (half
movement speed), capped at 15 minutes remaining. At full HP/stamina, no resource
is added and no penalty is charged; the menu explains that no boost was used.
The time-only countdown sits above the bottom-right health panel in a black box
with the game's border, and pauses in menus, dialogue, loading,
when unfocused and while the game is closed. It disappears when inactive.
The menu reuses the installed game's dialogue-panel and selection-button art;
these assets are never bundled with the mod.
God mode requires any completed ending recorded by the mod. It prevents HP,
stamina and silver consumption, clears penalties, and retains enemy locks.
Stored resources remain finite so disabling god mode restores normal rules.
Old completion history is not inferred from ambiguous quest/story flags; an
ending must be observed with the mod installed to establish the completion flag.

Enemies: each type unlocks after a new player-credited defeat after installing.
There is no inferred unlock migration from old inventory or quest progress.
Spawning requires a clear approach, walkable floor and an unoccupied grid cell.
It is unavailable while sailing/loading. Move to an open area if placement fails.

SAVES
The mod writes an 84-byte Isles.dat beside each slot's native Save.txt using
temporary-file replacement. The engine's resolved save_dir is used, including
custom save folders. Native saves are hashed to bind profiles to their contents;
missing, damaged or mismatched profiles start locked with default settings.
Back up/copy a whole save slot, including Isles.dat. Copying just Save.txt can
reset mod settings/unlocks. The mod never opens native saves for writing, though
the game itself continues its ordinary saves/autosaves. Save-as carries the
current profile to its destination. New game starts a fresh profile.

BUILD FROM SOURCE
On x86_64 Linux or WSL2 with Nix installed, run ./build.sh from the checkout
to build all eight Linux and Windows downloads and their checksums in dist/.
See README.md for separate mod and installer commands. For the developer
commands below, enter the shell with:
  nix --extra-experimental-features 'nix-command flakes' develop
The runtime tests need an environment that permits running 32-bit executables.
  python3 tools/build.py test
  python3 tools/test_runtime.py
  python3 tools/build_runtime.py
  python3 tools/package_release.py
  python3 tools/package_source.py
With a private supported vanilla game copy, also run:
  python3 tools/verify_runtime_install.py "/path/to/original/RPG_001.exe"
All installer verification uses temporary directories, never an active install.
The production runtime/loader are Rust, with the original assembly hooks.
C reference implementations remain under tests/reference for parity tests.
Build, packaging and installer utilities remain Python. This Rust port has
passed automated fixtures; live gameplay validation of the new port is pending.
The legacy tools/build.py build / tools/install.py are v1.10 maintenance tools;
they are not the Isles runtime installer. Runtime building needs no game copy.

DISTRIBUTION / GITHUB
Publish this project directory only, never the parent game installation.
The standalone code repository is the source of truth. See README.md for builds,
automated checks and release downloads.
The release ZIP contains mod code, offset/hash metadata, installer and license.
It does NOT contain the game executable, assets, decoded script, player saves,
or the locally assembled isles.bin. Installation extracts the native movement
fallback from each user's verified original game, so it is never redistributed.
The source allowlist also excludes all private build/test/save output.
No GitHub remote, repository or release is created automatically.

VALIDATION / LIMITS
This is an alpha, not a full-campaign compatibility claim. Isolated tests cover
rules, codec, menu actions, load/autosave lifecycle, profile IO, placement,
resource interception, timer behavior and the existing controller regressions.
The installer is tested for clean/repeat install, integrity checks, exact
restore and rejection of unknown executables/corrupted backups or modules.
Live test findings and remaining campaign checks are in docs/native-integration.txt.
All four ending branches, every enemy subtype, scripted encounters, sailing,
and all map transitions still need broader campaign testing. The native menu
and new introduction are currently English. Retain backups when testing mods.

LOCAL ARTWORK OVERRIDE
An isles-menu.png beside RPG_001.exe replaces the Mod Settings background.
It renders as a 552x220 panel at (44,44), aligned over the native Options panel.
The local 1988x791 artwork is loaded at full resolution; image dimensions are
queried automatically. The reference-derived floral frame remains outside this source repository;
see docs/ARTWORK.md for provenance and distribution status. Copy it separately
for local use; existing public archives and installer do not manage this optional
artwork. Without it, the native dialogue texture remains the fallback.
Mod text matches the native Options font: regular Arial, reference size 15.
Movement uses two columns; page navigation and close actions share the bottom row. With the floral frame, text is dark on cream and
the penalty timer moves inside the frame while the menu is open.

Debug builds only: F6 includes a fifth page, Debug Trips. Select a city and
press Enter (or click it with Mouse In Menus enabled) to travel to its normal
arrival marker. Destinations: Sadaqah Town, City of Shifa, Port Tahara,
Pirates Cove, City of Ihsan, City of Sih'ra, Tauheed City and Al-Hadid.
Travel requires a living, loaded character on foot. Land and leave boats first.
Production builds omit this page and the travel implementation entirely.

0.1.12: equipped item icons now share the bag's quality-color borders.
Inventory mouse selection covers cell seams and merchant stock, and refreshes
when returning to inventory. Dialogs block selection behind them.

0.1.20: F6 > Environment > Flora Faces Player. On (default) keeps the original
camera-facing scenery. Off uses fixed four-plane stars with the original art
for trees, ordinary rocks, bushes, flowers/grass, cacti and corn. The setting
applies while playing and persists with the character profile. Restore Defaults
returns it to On. Installation generates the alternate meshes locally from
your game files. The normal installer restores originals when removing the mod.
