#!/usr/bin/env python3
"""Exercise the runtime installer in disposable game directories."""
import argparse
from pathlib import Path
import tempfile
import install
import install_runtime
import help_text
from test_flora import fixtures

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('original',type=Path)
    a=p.parse_args();original=a.original.read_bytes()
    assert install.digest(original)==install.ORIGINAL_SHA256
    with tempfile.TemporaryDirectory(prefix='isles-install-test-') as td:
        root=Path(td);fixtures(root);game=root/'RPG_001.exe';game.write_bytes(original)
        intro=root/'intro.txt'
        intro.write_text('First line.\nSecond line.\n',encoding='utf-8')
        assert help_text.read_body(intro)=='First line. Second line.'
        for invalid in ('', 'Bad;separator', 'Bad\0text'):
            intro.write_text(invalid,encoding='utf-8')
            try:help_text.read_body(intro)
            except ValueError:pass
            else:raise AssertionError('Invalid introduction accepted')
        help_file=root/'strings/English/Strings_Menu.txt';help_file.parent.mkdir(parents=True)
        entries=['owned test placeholder']*300
        entries[294]='\nMouse look, clickable menus and WASD enabled.'
        entries[295]='\nOld test help'
        help_original=';'.join(entries).encode('utf-16');help_file.write_bytes(help_original)
        repaired=help_text.update(help_original)
        assert len(repaired.decode('utf-16').split(';'))==len(entries)
        assert help_text.update(repaired)==repaired
        broken=repaired.decode('utf-16').split(';')
        broken[296:296]=list(help_text._legacy_tails)*10
        assert help_text.update(';'.join(broken).encode('utf-16'))==repaired
        assert repaired.decode('utf-16').split(';')[296:]==entries[296:]
        install_runtime.manage('install',root)
        expected=game.read_bytes();module=(root/'isles.bin').read_bytes()
        assert help_text.read_body(help_text.BUILT) in help_file.read_text(encoding='utf-16')
        install_runtime.manage('check',root);install_runtime.manage('install',root)
        assert game.read_bytes()==expected and (root/'isles.bin').read_bytes()==module
        assert help_file.read_bytes()==repaired
        install_runtime.manage('restore',root)
        assert game.read_bytes()==original and not (root/'isles.bin').exists()
        assert help_file.read_bytes()==help_original
        install_runtime.manage('install',root)
        (root/'isles.bin').write_bytes(b'changed')
        try:install_runtime.manage('restore',root)
        except ValueError:pass
        else:raise AssertionError('Modified module accepted')
        assert game.read_bytes()==expected
        (root/'isles.bin').write_bytes(module)
        backup=root/install_runtime.BACKUP/'RPG_001.exe';backup.write_bytes(b'corrupt')
        try:install_runtime.manage('restore',root)
        except ValueError:pass
        else:raise AssertionError('Corrupt backup accepted')
        assert game.read_bytes()==expected
        backup.write_bytes(original);game.write_bytes(b'unknown')
        try:install_runtime.manage('install',root)
        except ValueError:pass
        else:raise AssertionError('Unknown game accepted')
        assert game.read_bytes()==b'unknown'
    print('PASS: clean/repeat install, integrity check, exact restore, unknown input, modified module and corrupt backup rejection.')
if __name__=='__main__':main()
