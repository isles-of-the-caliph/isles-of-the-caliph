#!/usr/bin/env python3
"""Install, check, or restore Isles of the Caliph. Close the game first."""
import argparse
import json
from pathlib import Path
import tempfile
import install
import assemble_runtime
import help_text
import flora_assets

ROOT = Path(__file__).resolve().parents[1]
BACKUP = 'isles-original-backup'

def require_closed(root):
    # Linux/Proton: only match the game process, never the calling installer.
    proc=Path('/proc')
    if not proc.exists(): return
    for entry in proc.iterdir():
        if not entry.name.isdigit(): continue
        try:
            name=(entry/'comm').read_text().strip().lower()
            if name == 'rpg_001.exe' and (entry/'cwd').resolve() == root.resolve():
                raise ValueError('Save and close the game before installing or restoring.')
        except (OSError, PermissionError): pass

def apply_changes(root, changes):
    for name, before, after in changes:
        path=root/name
        if path.is_symlink() or (path.read_bytes() if path.exists() else None) != before:
            raise ValueError('Files changed during preparation: '+name)
    applied=[]
    try:
        for name, before, after in changes:
            path=root/name
            path.parent.mkdir(parents=True, exist_ok=True)
            if after is None: path.unlink(missing_ok=True)
            else: install.write_atomic(path, after)
            applied.append((path,before))
    except Exception:
        for path,before in reversed(applied):
            if before is None: path.unlink(missing_ok=True)
            else: install.write_atomic(path,before)
        raise

def original_for(root, current):
    if install.digest(current) == install.ORIGINAL_SHA256:
        return current
    for path in [root/BACKUP/'RPG_001.exe', root/'caliph-controls-original-backup/RPG_001.exe',
                 root/'mouse-look-mod/backups/RPG_001.exe']:
        if path.exists():
            data = path.read_bytes()
            if install.digest(data) != install.ORIGINAL_SHA256:
                raise ValueError(f'Original backup failed verification: {path}')
            return data
    raise ValueError('A verified original executable backup is required to upgrade.')

def manage(action, root):
    game = root/'RPG_001.exe'
    module = root/'isles.bin'
    backup = root/BACKUP
    state_path = backup/'installed.json'
    help_file = root/'strings/English/Strings_Menu.txt'
    help_backup = backup/'Strings_Menu.txt'
    current = game.read_bytes()
    current_hash = install.digest(current)
    state = json.loads(state_path.read_text()) if state_path.exists() else None
    known = {install.ORIGINAL_SHA256, install.PATCHED_SHA256, *install.PREVIOUS_SHA256}
    if state:
        known.add(state['executable_sha256'])
    if current_hash not in known:
        raise ValueError('Unknown executable; no files changed. Requires Steam build 20356265 / 1.3.4.')
    if action == 'check':
        if state and current_hash == state['executable_sha256']:
            if not module.exists() or install.digest(module.read_bytes()) != state['module_sha256']:
                raise ValueError('Installed runtime module is missing or changed. Close the game, move any changed isles.bin aside, then reinstall.')
            flora_assets.verify(root, state.get('flora_sha256', {}))
            print('Isles of the Caliph installed; executable, runtime and scenery verified.')
        else:
            print('Supported game/control mod. Isles runtime is not installed.')
        return
    require_closed(root)
    menu_path = root/'isles-menu.png'
    if menu_path.is_symlink():
        raise ValueError('Refusing symlink: isles-menu.png')
    menu = menu_path.read_bytes() if menu_path.exists() else None
    owns_menu = (state and state['executable_sha256'] == current_hash and menu is not None
                 and state.get('menu_sha256') == install.digest(menu))
    if action == 'restore':
        if module.exists() and (not state or install.digest(module.read_bytes()) != state['module_sha256']):
            raise ValueError('Unrecognized isles.bin; refusing to remove it.')
        original = original_for(root, current)
        flora_changes, _ = flora_assets.prepare(root, state.get('flora_sha256', {}) if state and current_hash != install.ORIGINAL_SHA256 else {}, restore=True)
        restore_changes=flora_changes+[('RPG_001.exe',current,original)]
        if owns_menu: restore_changes.append(('isles-menu.png',menu,None))
        if module.exists(): restore_changes.append(('isles.bin',module.read_bytes(),None))
        if state and state.get('help_sha256') and help_file.exists() and help_backup.exists():
            if install.digest(help_file.read_bytes()) == state['help_sha256']:
                restore_changes.append(('strings/English/Strings_Menu.txt',help_file.read_bytes(),help_backup.read_bytes()))
            else:
                print('Independently edited help text retained.')
        apply_changes(root, restore_changes)
        # Keep original backup, installation metadata and per-save profiles.
        print('Original executable restored. Player saves and mod profiles retained.')
        return
    original = original_for(root, current)
    if state and state.get('experiment'):
        raise ValueError('Experimental scenery requires migration to original models before normal installation.')
    flora_changes, flora_hashes = flora_assets.prepare(root, state.get('flora_sha256', {}) if state and current_hash != install.ORIGINAL_SHA256 else {})
    if module.exists() and (not state or install.digest(module.read_bytes()) != state['module_sha256']):
        raise ValueError('Unrecognized isles.bin; no files changed.')
    with tempfile.TemporaryDirectory(prefix='isles-stage-') as td:
        staged = Path(td)
        assemble_runtime.stage(original, staged)
        exe_data = (staged/'RPG_001.exe').read_bytes()
        module_data = (staged/'isles.bin').read_bytes()
    backup.mkdir(exist_ok=True)
    original_path = backup/'RPG_001.exe'
    if original_path.exists() and install.digest(original_path.read_bytes()) != install.ORIGINAL_SHA256:
        raise ValueError('Original backup failed verification; no installation files changed.')
    if not original_path.exists():
        install.write_atomic(original_path, original)
    previous_help = help_file.read_bytes() if help_file.exists() else None
    updated_help = None
    if previous_help is not None:
        try:
            updated_help = help_text.update(previous_help)
        except UnicodeError:
            pass
        if updated_help is None:
            print('Unrecognized/custom English introduction retained.')
        elif not help_backup.exists():
            install.write_atomic(help_backup, previous_help)
    previous_module = module.read_bytes() if module.exists() else None
    previous_state = state_path.read_bytes() if state_path.exists() else None
    metadata = dict(
        version='0.1.24-alpha',
        build_flavor='debug' if module_data[48:52] == b'DBG1' else 'production',
        executable_sha256=install.digest(exe_data),
        module_sha256=install.digest(module_data),
        help_sha256=install.digest(updated_help) if updated_help else None,
        flora_sha256=flora_hashes,
    )
    changes=flora_changes+[('isles.bin',previous_module,module_data),('RPG_001.exe',current,exe_data)]
    if menu is None or owns_menu:
        artwork = (ROOT/'assets/isles-menu.png').read_bytes()
        metadata['menu_sha256'] = install.digest(artwork)
        if menu != artwork:
            changes.append(('isles-menu.png',menu,artwork))
    metadata = json.dumps(metadata, indent=2).encode()+b'\n'
    if updated_help is not None: changes.append(('strings/English/Strings_Menu.txt',previous_help,updated_help))
    changes.append((BACKUP+'/installed.json',previous_state,metadata))
    require_closed(root)
    apply_changes(root,changes)
    print('Isles of the Caliph installed. Launch normally; F6 opens Mod Settings after loading a save.')

def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('action', choices=['install', 'check', 'restore'])
    p.add_argument('game_folder', type=Path)
    a = p.parse_args()
    try:
        manage(a.action, a.game_folder.resolve())
    except (OSError, ValueError, KeyError) as error:
        p.exit(1, f'{error}\n')

if __name__ == '__main__':
    main()
