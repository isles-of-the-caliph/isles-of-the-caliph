# Mod Settings background

The installer uses `assets/isles-menu.png` for the F6 panel. The project author supplied this 1988 × 791 floral design, adapted from a stock-image reference, for inclusion in the installer. The MIT license covers the original code. The artwork is separate.

Both native installers and the Python installer place the PNG beside `RPG_001.exe` when the file is absent. They preserve an existing override. Restore removes a bundled image only while its recorded checksum still matches. The game scales the image to 552 × 220 logical pixels and uses its native dialogue texture if the PNG is absent.
