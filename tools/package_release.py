#!/usr/bin/env python3
"""Package only mod-owned code; never include the locally assembled game/module."""
from pathlib import Path
import argparse
import hashlib
import os
import struct
import zipfile
import help_text
ROOT=Path(__file__).resolve().parents[1]

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument("--debug",action="store_true",help="Explicitly package a developer build")
    parser.add_argument('--platform', choices=('linux','windows'), help='Label a platform download of the shared Windows game mod')
    args=parser.parse_args()
    if help_text.read_body(help_text.SOURCE)!=help_text.read_body(help_text.BUILT):
        raise ValueError('Introduction changed since build. Run tools/build_runtime.py first.')
    ci_download = os.environ.get('ISLES_CI_DOWNLOADS') == '1'
    owned = ['assets/isles-menu.png', 'LICENSE', 'build/runtime/core.bin',
             'build/runtime/patches.json', 'build/runtime/native-patches.json',
             'build/runtime/introduction.txt']
    if not ci_download:
        owned.extend(['README.md', 'README.txt', 'docs/BUILD.md', 'docs/RUST_PORT.md',
                      'docs/ARTWORK.md', 'docs/native-integration.txt', 'tools/install.py',
                      'tools/install_runtime.py', 'tools/migrate_flora.py', 'tools/flora_assets.py',
                      'tools/assemble_runtime.py', 'tools/help_text.py', 'tools/native-move.json'])
    core=(ROOT/'build/runtime/core.bin').read_bytes()
    assert len(core)<32768 and struct.unpack_from('<I',core,4)[0]==2
    # The distributable core has no native fallback, size or relocation table.
    assert struct.unpack_from('<I',core,8)[0]==0 and core[28:44]==bytes(16)
    debug=core[48:52]==b'DBG1'
    if debug != args.debug:
        raise ValueError('Build flavor mismatch: rebuild with matching --debug (or omit it for production).')
    dest=ROOT/'dist';dest.mkdir(exist_ok=True)
    archive=dest/('isles-of-the-caliph-0.1.24-alpha'+('-debug' if debug else '')+'.zip')
    if args.platform:
        flavor = 'debug' if debug else 'release'
        archive = dest / f'isles-mod-0.1.24-alpha-{args.platform}-x86_64-{flavor}.zip'
    contents={name:(ROOT/name).read_bytes() for name in owned}
    if ci_download:
        # The smaller archive omits docs/ARTWORK.md, which explains the license scope.
        contents['LICENSE'] = b'The MIT license below covers the mod code only. The menu artwork is separate.\n\n' + contents['LICENSE']
    else:
        contents['SHA256SUMS.txt']=''.join(hashlib.sha256(data).hexdigest()+'  '+name+'\n'
                                          for name,data in sorted(contents.items())).encode()
    with zipfile.ZipFile(archive,'w',zipfile.ZIP_DEFLATED) as z:
        for name,data in sorted(contents.items()):
            info=zipfile.ZipInfo('isles-of-the-caliph/'+name,(2026,10,12,0,0,0))
            info.compress_type=zipfile.ZIP_DEFLATED;info.external_attr=0o100644<<16
            z.writestr(info,data)
    if not ci_download:
        archive.with_suffix('.zip.sha256').write_text(hashlib.sha256(archive.read_bytes()).hexdigest()+'  '+archive.name+'\n')
    print(archive)
    print('Contains mod code only. Original game routine is extracted from the user-owned game at installation.')
if __name__=='__main__':main()
