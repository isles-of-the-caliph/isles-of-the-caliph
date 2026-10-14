#!/usr/bin/env python3
"""Install, check, or restore Isles of the Caliph. Close the game first."""
import argparse
import json
from pathlib import Path
import tempfile
import install
import assemble_runtime
import help_text

ROOT = Path(__file__).resolve().parents[1]
BACKUP = 'isles-original-backup'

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
            print('Isles of the Caliph installed; executable and runtime verified.')
        else:
            print('Supported game/control mod. Isles runtime is not installed.')
        return
    if action == 'restore':
        if module.exists() and (not state or install.digest(module.read_bytes()) != state['module_sha256']):
            raise ValueError('Unrecognized isles.bin; refusing to remove it.')
        original = original_for(root, current)
        install.write_atomic(game, original)
        if module.exists():
            module.unlink()
        if state and state.get('help_sha256') and help_file.exists() and help_backup.exists():
            if install.digest(help_file.read_bytes()) == state['help_sha256']:
                install.write_atomic(help_file, help_backup.read_bytes())
            else:
                print('Independently edited help text retained.')
        # Keep original backup, installation metadata and per-save profiles.
        print('Original executable restored. Player saves and mod profiles retained.')
        return
    original = original_for(root, current)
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
    metadata = json.dumps(dict(version='0.1.3-alpha', executable_sha256=install.digest(exe_data),
                               module_sha256=install.digest(module_data),
                               help_sha256=install.digest(updated_help) if updated_help else None), indent=2).encode()+b'\n'
    try:
        install.write_atomic(module, module_data)
        install.write_atomic(game, exe_data)
        if updated_help is not None:
            install.write_atomic(help_file, updated_help)
        install.write_atomic(state_path, metadata)
    except Exception:
        install.write_atomic(game, current)
        if updated_help is not None:
            install.write_atomic(help_file, previous_help)
        if previous_module is None:
            module.unlink(missing_ok=True)
        else:
            install.write_atomic(module, previous_module)
        if previous_state is None:
            state_path.unlink(missing_ok=True)
        else:
            install.write_atomic(state_path, previous_state)
        raise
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
