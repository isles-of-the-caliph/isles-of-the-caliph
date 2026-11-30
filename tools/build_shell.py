"""Enter the repository's build environment for standalone build commands."""
import os
from pathlib import Path
import shutil
import sys


def enter():
    if not sys.platform.startswith("linux"):
        raise SystemExit("Build on x86_64 Linux or in an x86_64 WSL2 distribution.")
    if os.environ.get("ISLES_BUILD_SHELL") == "1":
        return
    nix = shutil.which("nix")
    if nix is None:
        raise SystemExit("Install Nix on x86_64 Linux or WSL2 to use the project build environment.")
    script = Path(sys.argv[0]).resolve()
    os.chdir(Path(__file__).resolve().parents[1])
    os.execv(nix, [nix, "--extra-experimental-features", "nix-command flakes",
                   "develop", "--no-update-lock-file", "--command", "python3",
                   str(script), *sys.argv[1:]])
