#!/usr/bin/env python3
"""Check the two public ZIPs on their target OS without using game files."""
import argparse
import hashlib
import os
from pathlib import Path, PurePosixPath
import subprocess
import sys
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parents[1]
CI_DOWNLOADS = os.environ.get("ISLES_CI_DOWNLOADS") == "1"


def verify_checksums(path, archive, prefix):
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    expected = f"{digest}  {path.name}"
    if path.with_suffix(".zip.sha256").read_text().strip() != expected:
        raise ValueError(f"Archive checksum mismatch for {path.name}")
    verified = []
    for name in sorted(archive.namelist()):
        relative = name[len(prefix):]
        if relative != "SHA256SUMS.txt":
            checksum = hashlib.sha256(archive.read(name)).hexdigest()
            verified.append(f"{checksum}  {relative}")
    if archive.read(prefix + "SHA256SUMS.txt").decode().splitlines() != verified:
        raise ValueError(f"Internal checksum manifest mismatch for {path.name}")


def verify_archive(path, destination, prefix=""):
    with zipfile.ZipFile(path) as archive:
        names = archive.namelist()
        if len(names) != len(set(names)):
            raise ValueError(f"Duplicate entries in {path.name}")
        for name in names:
            member = PurePosixPath(name)
            if (member.is_absolute() or ".." in member.parts or "\\" in name
                    or ":" in name or not name.startswith(prefix)):
                raise ValueError(f"Unexpected archive path {name}")
        if not CI_DOWNLOADS:
            verify_checksums(path, archive, prefix)
        archive.extractall(destination)
    return {name[len(prefix):] for name in names}


def rejects_unknown(command, game):
    result = subprocess.run([*command, "install", str(game)], capture_output=True, text=True)
    if result.returncode == 0 or "Unknown executable" not in result.stderr:
        raise ValueError(f"Unexpected installer result: {result.stderr}")
    if list(game.iterdir()) != [game / "RPG_001.exe"] or (game / "RPG_001.exe").read_bytes() != b"fixture":
        raise ValueError("Installer changed files in an unsupported game directory")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("platform", choices=("linux", "windows"))
    parser.add_argument("flavor", choices=("debug", "release"))
    parser.add_argument("--gui", action="store_true", help="Expect a bundled patcher and its notices")
    args = parser.parse_args()
    suffix = ".exe" if args.platform == "windows" else ""
    cli = "isles-installer" + suffix
    patcher = "isles-patcher" + suffix
    # A clean CI build should contain exactly one archive for each matching name.
    def download(component):
        match, = (ROOT / "dist").glob(f"isles-{component}-*-{args.platform}-x86_64-{args.flavor}.zip")
        return match

    with tempfile.TemporaryDirectory() as td:
        temp = Path(td)
        mod = temp / "isles-of-the-caliph"
        mod_names = verify_archive(download("mod"), temp, "isles-of-the-caliph/")
        if CI_DOWNLOADS:
            expected_mod = {"LICENSE", "assets/isles-menu.png", "build/runtime/core.bin",
                            "build/runtime/patches.json", "build/runtime/native-patches.json",
                            "build/runtime/introduction.txt"}
            if mod_names != expected_mod:
                raise ValueError(f"Unexpected mod entries: {mod_names ^ expected_mod}")
        elif any(Path(n).suffix.lower() in {".exe", ".dll", ".mdl", ".wmb", ".sav"} or
               (n.endswith(".bin") and n != "build/runtime/core.bin") for n in mod_names):
            raise ValueError("Unexpected game or runtime binary in the mod ZIP")
        core = (mod / "build/runtime/core.bin").read_bytes()
        marker = b"DBG1" if args.flavor == "debug" else bytes(4)
        if core[48:52] != marker:
            raise ValueError("Packaged mod has the wrong flavor")
        native = temp / "native" / "isles-installer"
        installer_zip = download("installer")
        names = verify_archive(installer_zip, native.parent, "isles-installer/")
        package_version = installer_zip.name.removeprefix("isles-installer-").removesuffix(
            f"-{args.platform}-x86_64-{args.flavor}.zip"
        )
        expected = {cli, "LICENSE", "README.md", "THIRD_PARTY_NOTICES.txt"}
        if not CI_DOWNLOADS:
            expected.add("SHA256SUMS.txt")
        if args.gui:
            expected.update([patcher, "ARTWORK.txt", "FONT-LICENSE.txt", "MUSIC.txt"])
        if names != expected:
            raise ValueError(f"Unexpected installer entries: {names ^ expected}")
        artwork = (ROOT / "assets/isles-menu.png").read_bytes()
        if (mod / "assets/isles-menu.png").read_bytes() != artwork:
            raise ValueError("Mod ZIP contains a different menu image")
        for name in (cli, patcher) if args.gui else (cli,):
            executable_bytes = (native / name).read_bytes()
            if artwork not in executable_bytes:
                raise ValueError(f"{name} is missing the bundled menu image")
            if core not in executable_bytes:
                raise ValueError(f"{name} embeds a different mod")
        # ZipFile.extractall does not restore executable permission on POSIX.
        binary = native / cli
        for name in (cli, patcher) if args.gui else (cli,):
            executable = native / name
            executable.chmod(0o755)
            version = subprocess.check_output([str(executable), "--version"], text=True, timeout=30).strip()
            if version != f"{Path(name).stem} {package_version}":
                raise ValueError(f"Unexpected version from {name}: {version!r}")
        game = temp / "Synthetic Game"
        game.mkdir()
        (game / "RPG_001.exe").write_bytes(b"fixture")
        python_installer = (ROOT if CI_DOWNLOADS else mod) / "tools/install_runtime.py"
        rejects_unknown([sys.executable, str(python_installer)], game)
        rejects_unknown([str(binary)], game)
        print(f"Verified {args.platform} {args.flavor} downloads")


if __name__ == "__main__":
    main()
