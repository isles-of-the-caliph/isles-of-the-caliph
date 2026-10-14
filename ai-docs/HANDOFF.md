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
