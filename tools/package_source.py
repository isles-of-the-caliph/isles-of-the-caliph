#!/usr/bin/env python3
"""Create an explicit-allowlist source archive; never walk the game installation."""
from pathlib import Path
import hashlib, zipfile
ROOT=Path(__file__).resolve().parents[1]
def main():
    files=[ROOT/'build.sh',ROOT/'flake.nix',ROOT/'flake.lock',ROOT/'.github/workflows/build.yml',ROOT/'LICENSE',ROOT/'README.txt',ROOT/'.gitignore',ROOT/'assets/isles-menu.png',ROOT/'assets/introduction.txt',ROOT/'README.md',ROOT/'Cargo.toml',ROOT/'Cargo.lock',ROOT/'rust-toolchain.toml',ROOT/'.cargo/config.toml']
    patterns={'src':('*.rs','*.S','*.ld'),'tests':('*.c','*.h'),
              'installer':('Cargo.toml','Cargo.lock','README.md'), 'installer/src':('*.rs',),
              'installer/examples':('windows_dpi_probe.rs',), 'installer/tests':('*.rs',), 'installer/licenses':('MPL-2.0.txt','dasp_sample-MIT.txt','winapi-rs-MIT.txt'), 'installer/assets':('GameArial-Regular.ttf','FONT-LICENSE.txt','ember-caravan.png','ARTWORK.txt','ember-tide.ogg','MUSIC.txt'),
              'tests/reference':('*.c','*.h'),'tests/freestanding':('*.h',),
              'tools':('*.py','baseline.json','native-move.json','resource-hooks.json','flora-hooks.json'),'docs':('*.txt','*.md')}
    for folder,globs in patterns.items():
        for pattern in globs:files.extend((ROOT/folder).glob(pattern))
    manifest=ROOT/'installer/vendor-files.txt'
    files.append(manifest)
    for entry in manifest.read_text().splitlines():
        relative=Path(entry)
        if relative.is_absolute() or '..' in relative.parts or not entry.startswith('installer/vendor/miniquad-ply/'):
            raise ValueError(f'Unexpected vendor path: {entry}')
        files.append(ROOT/relative)
    dest=ROOT/'dist';dest.mkdir(exist_ok=True)
    path=dest/'isles-of-the-caliph-0.1.24-alpha-source.zip'
    with zipfile.ZipFile(path,'w',zipfile.ZIP_DEFLATED) as z:
        for p in sorted(set(files)):
            if p.is_symlink() or not p.is_file():raise ValueError(f'Unexpected source entry: {p}')
            member='isles-of-the-caliph/'+p.relative_to(ROOT).as_posix()
            info=zipfile.ZipInfo(member,(2026,10,12,0,0,0));info.compress_type=zipfile.ZIP_DEFLATED
            info.external_attr=(0o100755 if p == ROOT/'build.sh' else 0o100644)<<16;z.writestr(info,p.read_bytes())
    digest=hashlib.sha256(path.read_bytes()).hexdigest()
    path.with_suffix('.zip.sha256').write_text(digest+'  '+path.name+'\n')
    print(f'{len(set(files))} mod source files packaged; private game and test data excluded.')
    print(path)
if __name__=='__main__':main()
