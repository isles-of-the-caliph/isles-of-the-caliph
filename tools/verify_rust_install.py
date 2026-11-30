#!/usr/bin/env python3
"""Verify the native installer against Python in disposable game folders only."""
import argparse
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import install
import install_runtime
import help_text
from test_flora import fixtures


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('installer', type=Path)
    p.add_argument('original', type=Path, help='Private, verified vanilla RPG_001.exe')
    p.add_argument('--runner', type=Path, help='Optional Wine executable for a Windows build on Linux')
    args = p.parse_args()
    binary = args.installer.resolve()
    original = args.original.read_bytes()
    assert install.digest(original) == install.ORIGINAL_SHA256

    def run(action, root, success=True):
        command = ([str(args.runner)] if args.runner else []) + [str(binary), action, ('Z:' + str(root) if args.runner else str(root))]
        result = subprocess.run(command, capture_output=True, text=True)
        assert (result.returncode == 0) == success, (command, result.stdout, result.stderr)
        return result

    def snapshot(root):
        return {str(f.relative_to(root)): f.read_bytes() for f in root.rglob('*') if f.is_file() and f.name != 'installer.lock'}

    with tempfile.TemporaryDirectory(prefix='isles-native-verify-') as td:
        root = Path(td) / 'Game with spaces Ω'
        oracle = Path(td) / 'Python oracle'
        entries = ['\r\nOwned test text Ω 🐪'] * 300
        entries[294] = '\r\nMouse look, clickable menus and WASD enabled.'
        entries[295] = '\r\nOld introduction'
        help_original = ';'.join(entries).encode('utf-16')
        for folder in [root, oracle]:
            folder.mkdir()
            fixtures(folder)
            (folder / 'RPG_001.exe').write_bytes(original)
            help_file = folder / 'strings/English/Strings_Menu.txt'
            help_file.parent.mkdir(parents=True)
            help_file.write_bytes(help_original)
            (folder / 'Save_1').mkdir()
            (folder / 'Save_1/player.dat').write_bytes(b'unchanged save marker')
            (folder / 'Save_1/Isles.dat').write_bytes(b'unchanged profile marker')
        run('check', root)
        install_runtime.manage('install', oracle)
        run('install', root)
        expected_exe = (oracle / 'RPG_001.exe').read_bytes()
        expected_module = (oracle / 'isles.bin').read_bytes()
        expected_help = (oracle / 'strings/English/Strings_Menu.txt').read_bytes()
        menu = root / 'isles-menu.png'
        bundled_menu = (install_runtime.ROOT / 'assets/isles-menu.png').read_bytes()
        assert menu.read_bytes() == (oracle / menu.name).read_bytes() == bundled_menu
        def identical():
            for name in ['RPG_001.exe', 'isles.bin', 'strings/English/Strings_Menu.txt'] + list(json.loads((oracle / 'isles-original-backup/installed.json').read_bytes())['flora_sha256']):
                assert (root / name).read_bytes() == (oracle / name).read_bytes(), name
            assert json.loads((root / 'isles-original-backup/installed.json').read_bytes()) == json.loads((oracle / 'isles-original-backup/installed.json').read_bytes())
        identical()
        run('check', root)
        before = snapshot(root)
        run('install', root)
        assert snapshot(root) == before
        run('restore', root)
        assert (root / 'RPG_001.exe').read_bytes() == original
        assert not (root / 'isles.bin').exists()
        assert not menu.exists()
        assert (root / 'strings/English/Strings_Menu.txt').read_bytes() == help_original
        run('restore', root)
        # Both implementations can upgrade and restore each other's metadata.
        install_runtime.manage('install', root)
        run('install', root)
        identical()
        install_runtime.manage('check', root)
        install_runtime.manage('restore', root)
        assert not menu.exists()
        # An identical image supplied by the player still belongs to the player.
        menu.write_bytes(bundled_menu)
        run('install', root)
        install_runtime.manage('restore', root)
        assert menu.read_bytes() == bundled_menu
        menu.unlink()
        # Upgrade from metadata written before artwork was bundled.
        run('install', root)
        state_path = root / 'isles-original-backup/installed.json'
        legacy = json.loads(state_path.read_bytes())
        del legacy['menu_sha256']
        state_path.write_text(json.dumps(legacy))
        menu.unlink()
        install_runtime.manage('install', root)
        assert menu.read_bytes() == bundled_menu
        menu.write_bytes(b'custom player artwork')
        run('install', root)
        run('restore', root)
        assert menu.read_bytes() == b'custom player artwork'
        run('install', root)
        for name, replacement in [('isles.bin', b'changed module'), ('isles-original-backup/RPG_001.exe', b'corrupt backup'), ('RPG_001.exe', b'unknown game'), ('isles-original-backup/installed.json', b'{broken')]:
            path = root / name
            saved = path.read_bytes()
            path.write_bytes(replacement)
            before = snapshot(root)
            run('install', root, False)
            run('restore', root, False)
            assert snapshot(root) == before, name
            path.write_bytes(saved)
        (root / 'isles.bin').unlink()
        run('check', root, False)
        run('install', root)
        assert (root / 'isles.bin').read_bytes() == expected_module
        # Preserve an independently edited introduction when restoring.
        help_file = root / 'strings/English/Strings_Menu.txt'
        custom = b'custom text, retained byte-for-byte'
        help_file.write_bytes(custom)
        run('restore', root)
        assert help_file.read_bytes() == custom
        run('install', root)
        assert help_file.read_bytes() == custom
        run('restore', root)
        # Historical delimiter repair remains independent of embedded wording.
        broken = expected_help.decode('utf-16').split(';')
        broken[296:296] = list(help_text._legacy_tails) * 3
        help_file.write_bytes(';'.join(broken).encode('utf-16'))
        run('install', root)
        assert help_file.read_bytes() == expected_help
        assert (root / 'RPG_001.exe').read_bytes() == expected_exe
        for name in ['player.dat', 'Isles.dat']:
            assert (root / 'Save_1' / name).read_bytes() == (oracle / 'Save_1' / name).read_bytes()
        run('bad-command', root, False)
        if sys.platform == 'linux' and not args.runner:
            # A disposable process mimics Wine's mapped executable and comm name.
            # It never executes game code, sends input, or uses the real game folder.
            observer = subprocess.Popen([sys.executable, '-c',
                'import ctypes,mmap,sys; f=open(sys.argv[1],"rb"); m=mmap.mmap(f.fileno(),0,access=mmap.ACCESS_READ); '
                'ctypes.CDLL(None).prctl(15,b"RPG_001.exe",0,0,0); print("ready",flush=True); sys.stdin.read()',
                str(root / 'RPG_001.exe')], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
            try:
                assert observer.stdout.readline().strip() == 'ready'
                before = snapshot(root)
                run('install', root, False)
                run('restore', root, False)
                assert snapshot(root) == before
            finally:
                observer.communicate('')
    print('PASS: Rust/Python byte parity, repeat install, cross-installer upgrades/restores, missing module repair, corrupt input rejection, Unicode paths/text, introduction repair, and untouched save/profile files.')


if __name__ == '__main__':
    main()
