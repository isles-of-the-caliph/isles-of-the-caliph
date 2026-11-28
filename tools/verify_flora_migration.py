#!/usr/bin/env python3
"""Private disposable upgrade/rollback test using the owner's experiment backups."""
import json, shutil, subprocess, sys, tempfile
from pathlib import Path
import flora_assets, migrate_flora

def main():
    game=Path(sys.argv[1]).resolve()
    with tempfile.TemporaryDirectory(prefix='isles-migration-check-') as td:
        root=Path(td)/'game';root.mkdir()
        names=set()
        for folder in ['isles-flora-depth-backup','isles-flora-depth-0.1.18-backup','isles-flora-depth-0.1.19-backup']:
            names.add(folder+'/manifest.json')
            manifest=json.loads((game/folder/'manifest.json').read_text())
            for name,item in manifest['files'].items():
                if name.lower().endswith('.mdl') and item['original_sha256']:names.add(folder+'/files/'+name)
                if folder.endswith('0.1.19-backup'):names.add(name)
        for name in ['RPG_001.exe','isles.bin','strings/English/Strings_Menu.txt','isles-original-backup/RPG_001.exe','isles-original-backup/Strings_Menu.txt','isles-original-backup/installed.json']:names.add(name)
        for p in game.iterdir():
            if p.is_file() and p.suffix.lower() in ['.png','.dds','.bmp','.tga','.pcx']:names.add(p.name)
        for name in names:
            dest=root/name;dest.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(game/name,dest)
        baseline={str(p.relative_to(root)):p.read_bytes() for p in root.rglob('*') if p.is_file()}
        tool=Path(migrate_flora.__file__)
        subprocess.run([sys.executable,str(tool),str(root),'--install'],check=True)
        state=json.loads((root/'isles-original-backup/installed.json').read_text())
        assert state['version']=='0.1.21-alpha' and 'experiment' not in state
        flora_assets.verify(root,state['flora_sha256'])
        for _ in range(2):
            subprocess.run([sys.executable,str(tool),str(root),'--restore'],check=True)
            actual={str(p.relative_to(root)):p.read_bytes() for p in root.rglob('*') if p.is_file() and migrate_flora.BACKUP not in p.parts}
            assert actual==baseline
    print('PASS: actual experimental asset migration and exact/repeated 0.1.19 rollback in disposable copy.')
if __name__=='__main__':main()
