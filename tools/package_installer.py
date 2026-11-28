#!/usr/bin/env python3
"""Package a standalone Rust installer, never game files or assembled isles.bin."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import zipfile

ROOT = Path(__file__).resolve().parents[1]
TARGETS = {'linux': ('x86_64-unknown-linux-gnu', 'isles-installer'),
           'windows': ('x86_64-pc-windows-gnu', 'isles-installer.exe')}


def notices(target, gui=False):
    metadata = json.loads(subprocess.check_output([
        'cargo', 'metadata', '--manifest-path', str(ROOT / 'installer/Cargo.toml'),
        '--locked', '--offline', '--format-version', '1', '--filter-platform', target, *( ['--features', 'gui'] if gui else [])], cwd=ROOT))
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
        if not licenses and package['name'].startswith('symphonia') and package['version'] == '0.5.5':
            assert package['license'] == 'MPL-2.0'
            licenses = [ROOT / 'installer/licenses/MPL-2.0.txt']
            texts.append(f"Unmodified {package['name']} source is available at "
                         f"https://crates.io/api/v1/crates/{package['name']}/{package['version']}/download")
        if not licenses and package['name'] != 'quad-rand':
            raise ValueError(f"Missing dependency license: {package['name']}")
        texts.append(f"{package['name']} {package['version']} ({package['license']})\n{package.get('repository', '')}\n")
        texts.extend(p.read_text() for p in licenses)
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
    p.add_argument('--gui', action='store_true', help='Package the native Linux Ply GUI')
    p.add_argument('--binary', type=Path, help='Explicit binary, e.g. a native Windows MSVC build')
    args = p.parse_args()
    target, name = TARGETS[args.platform]
    if args.gui:
        if args.platform != 'linux':
            p.error('The GUI currently targets native Linux only')
        name = 'isles-launcher'
    binary = args.binary or ROOT / 'installer/target' / target / 'release' / name
    if binary.is_symlink():
        raise ValueError('Installer must be a regular file')
    data = binary.read_bytes()
    if not data.startswith(b'\x7fELF' if args.platform == 'linux' else b'MZ'):
        raise ValueError('Unexpected executable format')
    contents = {name: data, 'LICENSE': (ROOT / 'LICENSE').read_bytes(),
                'README.md': (ROOT / 'installer/README.md').read_bytes(),
                'THIRD_PARTY_NOTICES.txt': notices(target, args.gui)}
    if args.gui:
        contents['FONT-LICENSE.txt'] = (ROOT / 'installer/assets/FONT-LICENSE.txt').read_bytes()
        contents['ARTWORK.txt'] = (ROOT / 'installer/assets/ARTWORK.txt').read_bytes()
        contents['MUSIC.txt'] = (ROOT / 'installer/assets/MUSIC.txt').read_bytes()
    contents['SHA256SUMS.txt'] = ''.join(hashlib.sha256(data).hexdigest() + '  ' + name + '\n'
                                        for name, data in sorted(contents.items())).encode()
    dest = ROOT / 'dist'
    dest.mkdir(exist_ok=True)
    stem = 'isles-launcher' if args.gui else 'isles-installer'
    archive = dest / f'{stem}-0.1.20-alpha-{args.platform}-x86_64.zip'
    with zipfile.ZipFile(archive, 'w', zipfile.ZIP_DEFLATED) as z:
        for entry, data in sorted(contents.items()):
            info = zipfile.ZipInfo(entry, (2026, 10, 14, 0, 0, 0))
            info.compress_type = zipfile.ZIP_DEFLATED
            info.external_attr = (0o100755 if entry == name else 0o100644) << 16
            z.writestr(info, data)
    archive.with_suffix('.zip.sha256').write_text(hashlib.sha256(archive.read_bytes()).hexdigest() + '  ' + archive.name + '\n')
    print(archive)


if __name__ == '__main__':
    main()
