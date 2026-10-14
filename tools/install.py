#!/usr/bin/env python3
"""Patch your own Islands of the Caliph installation. Python 3, no extra packages."""
import argparse
import json
import os
from pathlib import Path
import struct
import hashlib
import tempfile

HERE = Path(__file__).resolve().parent
ORIGINAL_SHA256 = "d6addadb25d6c04d235cf8701075f76160da018b52b3c0ad4babcac311a2c498"
PATCHED_SHA256 = "f978e436408f61b2c53dfce68c1d5521719990c21715b97b941c9db8a1bb2d4a"
PREVIOUS_SHA256 = ("9b6690be65a9411314ad4275034de10a43cebc61b103126cbd3e1d3f8b078964", "260cd6aa89d50ab7e353843e2b26a5371fd1946f14badecdb79f37b13a60ce47", "06bcc05ac472481a06126b0c649d7d6391cac5b3c48411a31871cc0b463b0adf", "01b9fa505377624f26186eb76101c3a8abc42f3c7a3bb25b5cdeca0a2a21b3fe", "8dd1e6e8e9ad1e4ff723ae5e87aa97f4d17ddf5e4a3672aa29c29dbb11503a6b", "0641f1e59758f03c9604eac19b46d5ab15b2e64687ba70b69800a224a8875b81", "22e583b6fe07ff74a6695b75b19bb1cf486d70d18a0ba1cd23dbcee28ec2ba9b", "cb857db0cd9e8e1478f19b0022df4284266600cd623ffd4f26429ce04a4229b6", "21807cd194e7faa71f89c60c10ffe02fbbca1400b0a2132353bbfae306c52763", "f3d5a7f038f927f9d6b0b8148c27e1699fda09b884d980711707325216660b2b")
STREAM = 0xF0A4
def digest(data):
    return hashlib.sha256(data).hexdigest()

def unpack(data):
    expected = struct.unpack_from('<I', data, STREAM-4)[0]
    if expected != 6528000:
        raise ValueError('Unexpected compiled-script size; unsupported game version.')
    ring = bytearray(4096)
    out = bytearray()
    cursor, write = STREAM, 4078
    while len(out) < expected:
        flags = data[cursor]
        cursor += 1
        for bit in range(8):
            if len(out) == expected:
                break
            if flags & (1 << bit):
                value = data[cursor]
                cursor += 1
                out.append(value)
                ring[write] = value
                write = (write+1) & 4095
            else:
                a, b = data[cursor:cursor+2]
                cursor += 2
                pos = a | ((b & 240) << 4)
                for k in range((b & 15)+3):
                    value = ring[(pos+k) & 4095]
                    out.append(value)
                    ring[write] = value
                    write = (write+1) & 4095
    if len(out) != expected:
        raise ValueError('Invalid compressed script.')
    return out

def pack_literals(script):
    # Valid LZSS stream using literal groups. No proprietary packer required.
    return b''.join(b'\xff'+script[i:i+8] for i in range(0,len(script),8))


def write_atomic(path, data):
    mode = path.stat().st_mode if path.exists() else None
    fd, name = tempfile.mkstemp(prefix=path.name + ".", suffix=".tmp", dir=path.parent)
    try:
        with os.fdopen(fd, "wb") as stream:
            stream.write(data)
        if mode is not None:
            os.chmod(name, mode)
        os.replace(name, path)
    finally:
        if os.path.exists(name):
            os.unlink(name)

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=("install", "restore", "check"))
    parser.add_argument("game_folder", nargs="?", type=Path, default=HERE.parent,
                        help="Folder containing RPG_001.exe; defaults to this package's parent")
    args = parser.parse_args()
    root = args.game_folder.resolve()
    game = root / "RPG_001.exe"
    backup_dir = root / "caliph-controls-original-backup"
    backup = backup_dir / "RPG_001.exe"
    current = game.read_bytes()
    current_hash = digest(current)
    if current_hash not in (ORIGINAL_SHA256, PATCHED_SHA256, *PREVIOUS_SHA256):
        raise ValueError("Unsupported or modified executable. Requires the original Steam build 20356265 (1.3.4). No files changed.")
    if args.action == "check":
        print("Latest control mod installed." if current_hash == PATCHED_SHA256 else "Previous control mod installed; ready to upgrade." if current_hash in PREVIOUS_SHA256 else "Original supported game; ready to patch.")
        return
    if args.action == "restore":
        if current_hash == ORIGINAL_SHA256:
            print("The executable is already original.")
        else:
            original = backup.read_bytes()
            if digest(original) != ORIGINAL_SHA256:
                raise ValueError("Original backup failed verification; refusing to restore.")
            write_atomic(game, original)
        help_file = root / "strings" / "English" / "Strings_Menu.txt"
        help_backup = backup_dir / "Strings_Menu.txt"
        help_hash = backup_dir / "help-patched.sha256"
        if help_backup.exists() and help_hash.exists() and help_file.exists():
            if digest(help_file.read_bytes()) == help_hash.read_text().strip():
                write_atomic(help_file, help_backup.read_bytes())
            else:
                print("Help text changed separately; left it untouched.")
        print("Original executable restored. Saves and settings were not changed.")
        return
    if current_hash == PATCHED_SHA256:
        print("This version is already installed.")
        return
    original = current if current_hash == ORIGINAL_SHA256 else backup.read_bytes()
    if digest(original) != ORIGINAL_SHA256:
        raise ValueError("Verified original backup required to upgrade.")
    script = unpack(original)
    for patch in json.loads((HERE / "patches.json").read_text()):
        off = patch["offset"]
        payload = bytes.fromhex(patch["patched"])
        if digest(script[off:off+len(payload)]) != patch["original_sha256"]:
            raise ValueError("Patch location failed verification; no files changed.")
        script[off:off+len(payload)] = payload
    updated = original[:STREAM] + pack_literals(script)
    if digest(updated) != PATCHED_SHA256 or unpack(updated) != script:
        raise ValueError("Patched executable failed verification; no files changed.")
    if backup.exists() and digest(backup.read_bytes()) != ORIGINAL_SHA256:
        raise ValueError("An unrelated backup exists; refusing to overwrite it.")
    backup_dir.mkdir(exist_ok=True)
    if not backup.exists():
        write_atomic(backup, original)
    write_atomic(game, updated)
    # Text entries are semicolon-delimited. Keep replacements delimiter-free.
    help_file = root / "strings" / "English" / "Strings_Menu.txt"
    if help_file.exists():
        original_help = help_file.read_bytes()
        try:
            text = original_help.decode("utf-16")
            old = "You may notice that your mouse does not work here - this is by design."
            prior = "WASD moves. Mouse looks freely. Attack/use: left mouse or R. Block: right mouse or Space. Menus: point and click, or arrows and Enter. Right-click goes back. Alt-Tab releases the mouse. F8 toggles capture."
            if old in text or prior in text:
                text = text.replace(old, "Mouse look, clickable menus and WASD enabled.")
                old2 = "Islands of the Caliph currently only supports keyboard inputs so use movement keys (default W A S D and Enter) to interact with the menu. You can adjust the keybindings by clicking the options button in the main menu. Note: Some changes require you to restart the game."
                text = text.replace(old2, "WASD moves. Mouse looks freely. Attack/use: left mouse or R. Block: right mouse or Space. Menus: point and click, or arrows and Enter. Right-click goes back. Alt-Tab releases the mouse. F8 toggles capture. Minus (-) toggles indoor/outdoor lighting.")
                text = text.replace(prior, prior + " Minus (-) toggles indoor/outdoor lighting.") if "Minus (-) toggles" not in text else text
                if "Equals (=) toggles fly mode." not in text:
                    text = text.replace("Minus (-) toggles indoor/outdoor lighting.", "Minus (-) toggles indoor/outdoor lighting. Equals (=) toggles fly mode. Page Up/Down flies vertically.")
                changed = text.encode("utf-16")
                if text.count(";") != original_help.decode("utf-16").count(";"):
                    raise ValueError("Help entry count changed")
                help_backup = backup_dir / "Strings_Menu.txt"
                if not help_backup.exists():
                    write_atomic(help_backup, original_help)
                write_atomic(backup_dir / "help-patched.sha256", digest(changed).encode())
                write_atomic(help_file, changed)
        except (UnicodeError, ValueError, OSError) as error:
            print("Executable installed, but optional help text was left unchanged:", error)
    print("Installed and verified. Launch normally through Steam. Keep caliph-controls-original-backup for uninstalling.")

if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, IndexError, struct.error) as error:
        raise SystemExit("Error: " + str(error))
