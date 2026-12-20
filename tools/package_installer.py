#!/usr/bin/env python3
"""Package a standalone Rust installer, never game files or assembled isles.bin."""
import argparse
import hashlib
import json
import os
import tempfile
import shutil
from pathlib import Path
import subprocess
import sys
import zipfile

ROOT = Path(__file__).resolve().parents[1]
TARGETS = {'linux': ('x86_64-unknown-linux-gnu', 'isles-installer'),
           'windows': ('x86_64-pc-windows-gnu', 'isles-installer.exe')}


def notices(target, gui=False):
    metadata = json.loads(subprocess.check_output([
        'cargo', 'metadata', '--manifest-path', str(ROOT / 'installer/Cargo.toml'),
        '--locked', '--format-version', '1', '--filter-platform', target, *( ['--features', 'gui'] if gui else [])], cwd=ROOT))
    nodes = {n['id']: n for n in metadata['resolve']['nodes']}
    reachable = set()
    pending = [metadata['resolve']['root']]
    while pending:
        package_id = pending.pop()
        if package_id in reachable:
            continue
        reachable.add(package_id)
        pending.extend(nodes[package_id]['dependencies'])
    texts = []
    for package in sorted(metadata['packages'], key=lambda p: p['name']):
        if package['id'] not in reachable or package['name'] == 'isles-installer':
            continue
        folder = Path(package['manifest_path']).parent
        licenses = sorted(p for p in folder.iterdir() if p.name.lower().startswith(('license', 'copying')))
        licenses = [p for p in licenses if p.is_file()]
        if not licenses and package['name'] == 'dasp_sample' and package['version'] == '0.11.0':
            assert package['license'] == 'MIT OR Apache-2.0'
            licenses = [ROOT / 'installer/licenses/dasp_sample-MIT.txt']
        # The published import-library crate omits the winapi-rs license files.
        if (not licenses and package['name'] == 'winapi-x86_64-pc-windows-gnu'
                and package['version'] == '0.4.0' and package['license'] == 'MIT/Apache-2.0'):
            licenses = [ROOT / 'installer/licenses/winapi-rs-MIT.txt']
        if not licenses and package['name'].startswith('symphonia') and package['version'] == '0.5.5':
            assert package['license'] == 'MPL-2.0'
            licenses = [ROOT / 'installer/licenses/MPL-2.0.txt']
            texts.append(f"Unmodified {package['name']} source is available at "
                         f"https://crates.io/api/v1/crates/{package['name']}/{package['version']}/download")
        if not licenses and package['name'] != 'quad-rand':
            raise ValueError(f"Missing dependency license: {package['name']}")
        texts.append(f"{package['name']} {package['version']} ({package['license']})\n{package.get('repository', '')}\n")
        texts.extend(p.read_text(encoding="utf-8") for p in licenses)
        if package['name'] == 'miniquad-ply':
            texts.append((ROOT / 'installer/vendor/miniquad-ply/ISLES-PATCHES.md').read_text())
        if not licenses:
            # quad-rand 0.2.3 declares MIT and authors in Cargo metadata but
            # ships no license file (the upstream repo has none either).
            assert package['license'] == 'MIT'
            texts.append('Authors: ' + ', '.join(package['authors']))
            texts.append('MIT license (declared by the package):\n' +
                         'Permission is hereby granted' +
                         (ROOT / 'LICENSE').read_text().split('Permission is hereby granted', 1)[1])
    return '\n\n'.join(texts).encode()


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('platform', choices=TARGETS)
    mode = p.add_mutually_exclusive_group()
    mode.add_argument('--gui', action='store_true', help='Package just the patcher')
    mode.add_argument('--bundle', action='store_true', help='Package the CLI and GUI together')
    p.add_argument('--debug', action='store_true', help='Package a debug installer and debug runtime')
    p.add_argument('--target', help='Exact Cargo target used to build the installer')
    p.add_argument('--binary', type=Path, help='Override path for a single executable')
    args = p.parse_args()
    target, cli = TARGETS[args.platform]
    if args.platform == 'windows' and sys.platform == 'win32':
        target = 'x86_64-pc-windows-msvc'
    if args.target:
        supported = {TARGETS[args.platform][0]}
        if args.platform == 'windows':
            supported.add('x86_64-pc-windows-msvc')
        if args.target not in supported:
            p.error('Target does not match the platform')
        target = args.target
    if args.binary and args.bundle:
        p.error('--binary supports one executable at a time')
    gui = args.gui or args.bundle
    patcher = 'isles-patcher.exe' if args.platform == 'windows' else 'isles-patcher'
    names = [cli, patcher] if args.bundle else [patcher if args.gui else cli]
    profile = 'debug' if args.debug else 'release'
    core = (ROOT / 'build/runtime/core.bin').read_bytes()
    if len(core) < 64 or core[48:52] != (b'DBG1' if args.debug else bytes(4)):
        raise ValueError('Package and runtime build flavors differ')
    contents = {}
    for name in names:
        binary = args.binary or ROOT / 'installer/target' / target / profile / name
        if binary.is_symlink() or not binary.is_file():
            raise ValueError(f'Expected a regular executable at {binary}')
        if args.platform == 'linux' and os.environ.get('ISLES_BUILD_SHELL') == '1':
            # Publish a conventional Linux ELF while keeping the local Nix binary runnable.
            with tempfile.TemporaryDirectory() as td:
                portable = Path(td) / name
                shutil.copy2(binary, portable)
                subprocess.run(['patchelf', '--set-interpreter', '/lib64/ld-linux-x86-64.so.2',
                                '--remove-rpath', str(portable)], check=True)
                data = portable.read_bytes()
        else:
            data = binary.read_bytes()
        if not data.startswith(b'\x7fELF' if args.platform == 'linux' else b'MZ') or core not in data:
            raise ValueError(f'{name} has the wrong format or embeds a different runtime')
        contents[name] = data
    contents.update({'LICENSE': (ROOT / 'LICENSE').read_bytes(),
                     'README.md': (ROOT / 'installer/README.md').read_bytes(),
                     'THIRD_PARTY_NOTICES.txt': notices(target, gui)})
    if gui:
        contents['FONT-LICENSE.txt'] = (ROOT / 'installer/assets/FONT-LICENSE.txt').read_bytes()
        contents['ARTWORK.txt'] = (ROOT / 'installer/assets/ARTWORK.txt').read_bytes()
        contents['MUSIC.txt'] = (ROOT / 'installer/assets/MUSIC.txt').read_bytes()
    ci_download = os.environ.get('ISLES_CI_DOWNLOADS') == '1'
    if not ci_download:
        contents['SHA256SUMS.txt'] = ''.join(hashlib.sha256(data).hexdigest() + '  ' + name + '\n'
                                            for name, data in sorted(contents.items())).encode()
    dest = ROOT / 'dist'
    dest.mkdir(exist_ok=True)
    stem = 'isles-patcher' if args.gui else 'isles-installer'
    archive = dest / f'{stem}-0.1.24-alpha-{args.platform}-x86_64-{profile}.zip'
    with zipfile.ZipFile(archive, 'w', zipfile.ZIP_DEFLATED) as z:
        for entry, data in sorted(contents.items()):
            info = zipfile.ZipInfo(stem + '/' + entry, (2026, 10, 14, 0, 0, 0))
            info.compress_type = zipfile.ZIP_DEFLATED
            info.external_attr = (0o100755 if entry in names else 0o100644) << 16
            z.writestr(info, data)
    if not ci_download:
        archive.with_suffix('.zip.sha256').write_text(hashlib.sha256(archive.read_bytes()).hexdigest() + '  ' + archive.name + '\n')
    print(archive)


if __name__ == '__main__':
    main()
