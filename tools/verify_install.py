#!/usr/bin/env python3
"""Verify the baseline against a user's game copy in temporary storage only."""
from pathlib import Path
import argparse, hashlib, json, shutil, subprocess, tempfile
import install
ROOT=Path(__file__).resolve().parents[1]
def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('original',type=Path,help='Verified vanilla RPG_001.exe')
    args=parser.parse_args();original=args.original.read_bytes()
    if hashlib.sha256(original).hexdigest()!=install.ORIGINAL_SHA256:
        parser.error('Expected the supported original executable; input was not modified.')
    with tempfile.TemporaryDirectory(prefix='isles-verify-') as td:
        temp=Path(td);package=temp/'package';package.mkdir();game=temp/'game';game.mkdir()
        shutil.copy2(ROOT/'tools/install.py',package/'patch.py')
        shutil.copy2(ROOT/'tools/baseline.json',package/'patches.json')
        exe=game/'RPG_001.exe';exe.write_bytes(original)
        def run(action):subprocess.run(['python3',str(package/'patch.py'),action,str(game)],check=True)
        run('install');assert hashlib.sha256(exe.read_bytes()).hexdigest()==install.PATCHED_SHA256
        run('check');run('install');run('restore');assert exe.read_bytes()==original
        exe.write_bytes(b'unsupported-game')
        rejected=subprocess.run(['python3',str(package/'patch.py'),'install',str(game)],capture_output=True)
        assert rejected.returncode and exe.read_bytes()==b'unsupported-game'
        # Corrupt backups must not be overwritten or used for restoration.
        exe.write_bytes(original);run('install')
        (game/'caliph-controls-original-backup/RPG_001.exe').write_bytes(b'corrupt')
        before=exe.read_bytes()
        rejected=subprocess.run(['python3',str(package/'patch.py'),'restore',str(game)],capture_output=True)
        assert rejected.returncode and exe.read_bytes()==before
    print('PASS: temporary clean/repeat install, check, exact restore, unsupported input and corrupt backup rejection.')
if __name__=='__main__':main()
