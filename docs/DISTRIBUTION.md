# Build, distribution, and deployment phase

## Delivery model

Recommended starting point: a public GitHub source repository under MIT, plus a versioned GitHub prerelease containing the runtime ZIP and SHA-256 file. Players supply their own supported game copy and run the Python installer locally. Deployment means installing into that local game folder; there is no hosted service.

Current source and runtime packaging tools use explicit allowlists. Source includes code, tests, tools, metadata, introduction, docs and agent guidance. Runtime includes installer tools, mod core/patch metadata, built introduction, license and player instructions. It excludes game binaries/assets/saves, decoded scripts, extracted routines and assembled isles.bin.

Generated archives go in ignored dist/. Do not commit generated build output. Do not copy the Steam directory or the optional local floral image into the repository. Archive checksums detect accidental changes; they are not cryptographic publisher signatures.

## Rust port packaging validation

The October 13 Rust port pins Rust 1.99.0 and the i586 target, includes Cargo files and Rust/reference-test sources in the explicit source allowlist, and rebuilds identical core/loader/patch metadata from an extracted source ZIP. The extracted release passes checksums and disposable install/check/reinstall/restore. These local packages are not published. Live testing of the Rust port remains a release prerequisite.

## Next-phase work

1. Establish one version source and derive UI labels, metadata, archive names and release notes from it. Choose a new prerelease version for the accumulated changes before public publication.
2. Pin/document the Linux compiler/binutils environment and run builds from a clean checkout and extracted source archive.
3. Add CI for source-only build/tests, introduction validation, package allowlist checks and checksums. CI must not need proprietary game files for these checks.
4. Keep installer roundtrip tests requiring a game copy local/private. Never upload that fixture or logs containing game bytes as CI artifacts.
5. Validate release extraction, clean install, repeat install, restore and upgrades from previously distributed versions, including preserving user text/artwork/saves.
6. Validate native Windows or clearly publish Linux/Proton as the tested target. Distinguish installer portability from runtime compatibility.
7. Use a manual release checklist initially. Add a tag-triggered release workflow only after artifact contents and versioning are reliable.

## Release checklist

- Build/tests pass from clean source with recorded toolchain versions.
- Archive contents audited; no proprietary or unlicensed files present.
- Extracted source builds; extracted release installs with Python alone.
- Private installer verification and copied-save live smoke checks recorded.
- README/version/support limits and changelog match the artifact.
- Optional artwork decision explicit; default uses the player's native textures.
- Attach runtime ZIP/checksum to the matching prerelease/tag, plus source ZIP if desired.
- Verify published asset hashes/download/install path after publication is authorized.

Creating this documentation does not publish a repository or release. Old archives left in the Steam development folder were not migrated.
