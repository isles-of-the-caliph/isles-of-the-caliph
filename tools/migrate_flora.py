#!/usr/bin/env python3
"""Migrate the private 0.1.19 experiment to the normal toggle build, with rollback.

Requires the verified prior experiment backups. Normal installs do not need this.
"""
import argparse, json, shutil, tempfile
from pathlib import Path
import flora_assets, install, install_runtime
BACKUP='isles-before-0.1.20-backup'

def prepare(game, staged):
    state=json.loads((game/'isles-original-backup/installed.json').read_text())
    if state.get('experiment')!='fixed-star-sprites' or state['version']!='0.1.19-alpha':
        raise ValueError('Migration requires the installed 0.1.19 star experiment')
    latest=json.loads((game/'isles-flora-depth-0.1.19-backup/manifest.json').read_text())
    for name,item in latest['files'].items():
        if install.digest((game/name).read_bytes())!=item['sha256']:raise ValueError('Changed experiment file: '+name)
    files={p.name.lower():p for p in game.iterdir() if p.is_file()}
    original={}
    for name in flora_assets.MODEL_NAMES+['corn_001.mdl']:
        for folder in ['isles-flora-depth-backup','isles-flora-depth-0.1.18-backup']:
            manifest=json.loads((game/folder/'manifest.json').read_text())
            matches=[n for n in manifest['files'] if n.lower()==name]
            if not matches:continue
            actual=matches[0];item=manifest['files'][actual]
            data=(game/folder/'files'/actual).read_bytes()
            if install.digest(data)!=item['original_sha256']:raise ValueError('Changed original scenery backup: '+actual)
            original[actual]=data;break
        else:raise ValueError('Original scenery missing: '+name)
    staged.mkdir(parents=True,exist_ok=True)
    textures=set(v[1].lower() for v in flora_assets.VARIANTS.values())
    for name,data in original.items():
        (staged/name).write_bytes(data);textures.add(flora_assets.read_model(data)[0].lower())
    for name in textures:shutil.copy2(files[name],staged/files[name].name)
    for name in ['RPG_001.exe','isles.bin','strings/English/Strings_Menu.txt','isles-original-backup/RPG_001.exe','isles-original-backup/Strings_Menu.txt']:
        path=staged/name;path.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(game/name,path)
    del state['experiment']
    (staged/'isles-original-backup/installed.json').write_text(json.dumps(state))
    install_runtime.manage('install',staged)
    changes=[]
    for p in staged.rglob('*'):
        if not p.is_file():continue
        name=p.relative_to(staged).as_posix();target=game/name
        before=target.read_bytes() if target.exists() else None;after=p.read_bytes()
        if before!=after:changes.append((name,before,after))
    return changes

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('game',type=Path);p.add_argument('--install',action='store_true');p.add_argument('--restore',action='store_true');args=p.parse_args()
    game=args.game.resolve();backup=game/BACKUP
    if args.install or args.restore: install_runtime.require_closed(game)
    if args.restore:
        manifest=json.loads((backup/'manifest.json').read_text());changes=[]
        for name,info in manifest.items():
            path=game/name;current=path.read_bytes() if path.exists() else None
            if (install.digest(current) if current is not None else None) not in [info['before'],info['after']]:raise ValueError('Changed file retained: '+name)
            data=(backup/'files'/name).read_bytes() if info['before'] else None
            if data is not None and install.digest(data)!=info['before']:raise ValueError('Changed rollback backup: '+name)
            changes.append((name,current,data))
        install_runtime.apply_changes(game,changes);print('Restored exact 0.1.19 installation.');return
    with tempfile.TemporaryDirectory(prefix='isles-flora-migrate-') as td:
        changes=prepare(game,Path(td))
        print('Prepared and verified',len(changes),'file changes.')
        if not args.install:return
        if backup.exists():raise ValueError('Existing rollback backup retained')
        backup.mkdir();manifest={}
        for name,before,after in changes:
            if before is not None:
                path=backup/'files'/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(before)
            manifest[name]={'before':install.digest(before) if before is not None else None,'after':install.digest(after)}
        (backup/'manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
        install_runtime.require_closed(game)
        install_runtime.apply_changes(game,changes)
        install_runtime.manage('check',game)
        print('Installed normal toggle build; exact 0.1.19 rollback retained in',backup)
if __name__=='__main__':main()
