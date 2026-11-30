#!/usr/bin/env python3
"""Build and package the native installer with its embedded mod."""
import argparse
import build_shell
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
    parser.add_argument("--prebuilt-runtime", action="store_true",
                        help="Embed an existing matching payload from build/runtime (default for Windows)")
    args = parser.parse_args()
    if args.test and args.platform == "windows":
        parser.error("Run cross-compiled Windows tests on a native Windows runner (see CI).")
    build_shell.enter()
    target = "x86_64-unknown-linux-gnu" if args.platform == "linux" else "x86_64-pc-windows-gnu"

    if args.platform == "linux" and not args.prebuilt_runtime:
        runtime = [sys.executable, "tools/build_runtime.py"]
        if args.debug:
            runtime.append("--debug")
        subprocess.run(runtime, cwd=ROOT, check=True)
    else:
        inputs = ("core.bin", "patches.json", "native-patches.json", "introduction.txt")
        if not all((ROOT / "build/runtime" / name).is_file() for name in inputs):
            parser.error("The prebuilt payload is incomplete. Copy all four matching mod files into build/runtime.")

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
