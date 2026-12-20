#!/usr/bin/env python3
"""Check installer ZIP layouts without proprietary fixtures or native builds."""
import hashlib
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import zipfile

import package_installer as package


class PackageLayoutTests(unittest.TestCase):
    def test_layouts(self):
        for platform in ('linux', 'windows'):
            for mode in ('cli', 'gui', 'bundle'):
                for ci in (False, True):
                    for debug in (False, True):
                        with self.subTest(platform=platform, mode=mode, ci=ci, debug=debug):
                            self.check_layout(platform, mode, ci, debug)

    def check_layout(self, platform, mode, ci, debug):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            core = bytes(48) + (b'DBG1' if debug else bytes(4)) + bytes(16)
            (root / 'build/runtime').mkdir(parents=True)
            (root / 'build/runtime/core.bin').write_bytes(core)
            target, cli = package.TARGETS[platform]
            gui = 'isles-patcher' + ('.exe' if platform == 'windows' else '')
            profile = 'debug' if debug else 'release'
            binaries = root / 'installer/target' / target / profile
            binaries.mkdir(parents=True)
            for name in (cli, gui):
                (binaries / name).write_bytes((b'MZ' if platform == 'windows' else b'\x7fELF') + core)
            for name in ('LICENSE', 'installer/README.md', 'installer/assets/FONT-LICENSE.txt',
                         'installer/assets/ARTWORK.txt', 'installer/assets/MUSIC.txt'):
                destination = root / name
                destination.parent.mkdir(parents=True, exist_ok=True)
                destination.write_text('Test notice\n')
            args = ['package_installer.py', platform, '--target', target]
            if mode != 'cli':
                args.append('--' + mode)
            if debug:
                args.append('--debug')
            with patch.object(package, 'ROOT', root), patch.object(package, 'notices', return_value=b'Notices'), \
                 patch('sys.argv', args), patch.dict(os.environ, {'ISLES_CI_DOWNLOADS': str(int(ci)), 'ISLES_BUILD_SHELL': '0'}), \
                 patch('builtins.print'):
                package.main()
            archive, = (root / 'dist').glob('*.zip')
            prefix = 'isles-patcher/' if mode == 'gui' else 'isles-installer/'
            executables = {cli, gui} if mode == 'bundle' else {gui if mode == 'gui' else cli}
            expected = executables | {'LICENSE', 'README.md', 'THIRD_PARTY_NOTICES.txt'}
            if mode != 'cli':
                expected |= {'FONT-LICENSE.txt', 'ARTWORK.txt', 'MUSIC.txt'}
            if not ci:
                expected.add('SHA256SUMS.txt')
            with zipfile.ZipFile(archive) as zipped:
                self.assertEqual(set(zipped.namelist()), {prefix + name for name in expected})
                for name in executables:
                    self.assertEqual(zipped.getinfo(prefix + name).external_attr >> 16, 0o100755)
                if not ci:
                    for line in zipped.read(prefix + 'SHA256SUMS.txt').decode().splitlines():
                        digest, name = line.split('  ', 1)
                        self.assertEqual(hashlib.sha256(zipped.read(prefix + name)).hexdigest(), digest)
            self.assertEqual(archive.with_suffix('.zip.sha256').exists(), not ci)


if __name__ == '__main__':
    unittest.main()
