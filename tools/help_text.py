"""Mod-owned English introduction; preserve all other game text entries."""
TITLE = ''
LEGACY_TITLE = 'Isles of the Caliph - QoL Mod'
from pathlib import Path
ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT/'assets/introduction.txt'
BUILT = ROOT/'build/runtime/introduction.txt'

def read_body(path):
    text = path.read_text(encoding='utf-8')
    if ';' in text or any(ord(c)<32 and c not in '\n\r\t' for c in text):
        raise ValueError(f'{path}: introduction cannot contain semicolons or control characters')
    body = ' '.join(text.split())
    if not body:
        raise ValueError(f'{path}: introduction must not be empty')
    return body

def build_intro():
    body = read_body(SOURCE)
    BUILT.parent.mkdir(parents=True, exist_ok=True)
    BUILT.write_text(body+'\n', encoding='utf-8')

# Exact historical corruption signatures: independent of editable wording.
_legacy_tail = 'rebind them in Mod Settings. Page Up/Down changes height. Arrows/Enter or mouse operate menus. Alt-Tab releases the cursor. Settings include time of day, +1 boosts and enemy spawning. Boosts add a Movement Speed Penalty: half speed for +1 minute, capped at 15 gameplay minutes. Defeat enemy types to unlock them. Complete any ending to unlock god mode.'
_legacy_tails = {_legacy_tail, _legacy_tail.replace(
    'Boosts add a Movement Speed Penalty:', 'Boosts cost')}

def update(data):
    text=data.decode('utf-16');parts=text.split(';')
    if len(parts)<=295:
        return None
    title=parts[294].strip()
    if title not in (TITLE, LEGACY_TITLE) and not title.startswith(('You may notice that your mouse does not work here',
                                               'Mouse look, clickable menus and WASD enabled')):
        return None
    body = read_body(BUILT)
    if title in (TITLE, LEGACY_TITLE):
        while len(parts)>296 and parts[296].strip() in _legacy_tails:
            del parts[296]
    for index,value in [(294,TITLE),(295,body)]:
        prefix=parts[index][:len(parts[index])-len(parts[index].lstrip())]
        parts[index]=prefix+value
    return ';'.join(parts).encode('utf-16')
