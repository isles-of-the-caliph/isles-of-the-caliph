#!/usr/bin/env python3
"""Build the native installer against an already-built runtime and package it."""
import argparse
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("platform", choices=("linux", "windows"))
    parser.add_argument("--debug", action="store_true", help="Embed the debug mod and use Cargo's dev profile")
    parser.add_argument("--gui", action="store_true", help="Include the graphical launcher alongside the CLI")
    parser.add_argument("--test", action="store_true", help="Run game-independent tests on the native host")
    args = parser.parse_args()
    if args.platform == "linux":
        target = "x86_64-unknown-linux-gnu"
    elif sys.platform == "win32":
        target = "x86_64-pc-windows-msvc"
    else:
        target = "x86_64-pc-windows-gnu"

    options = ["--manifest-path", "installer/Cargo.toml", "--target", target, "--locked"]
    features = []
    if args.debug:
        features.append("debug-tools")
    else:
        options.append("--release")
    if args.gui:
        features.append("gui")
    if features:
        options.extend(["--features", ",".join(features)])
    if args.test:
        subprocess.run(["cargo", "test", *options], cwd=ROOT, check=True)
    subprocess.run(["cargo", "build", "--bins", *options], cwd=ROOT, check=True)
    pack = [sys.executable, "tools/package_installer.py", args.platform, "--target", target]
    if args.debug:
        pack.append("--debug")
    if args.gui:
        pack.append("--bundle")
    subprocess.run(pack, cwd=ROOT, check=True)


if __name__ == "__main__":
    main()
