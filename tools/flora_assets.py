"""Generate optional sprite stars locally from player-owned MDL7 files.

No game assets are distributed. Original named meshes stay available for On.
"""
import hashlib, json, math, struct
from pathlib import Path

MODEL_NAMES = ([f"tree_{i:03}.mdl" for i in range(1,8)] +
    [f"rock_{i:03}.mdl" for i in range(1,9)] +
    [f"bush_{i:03}.mdl" for i in range(1,4)] +
    [f"cactus_{i:03}.mdl" for i in range(1,4)] +
    [f"atol_tree_{i}.mdl" for i in range(1,4)] +
    ["atol_bush_1.mdl", "jungle_tree_001.mdl", "grass_001.mdl"])

def digest(data): return hashlib.sha256(data).hexdigest()

def read_model(data):
    if data[:4] != b"MDL7" or struct.unpack_from("<3I",data,4) != (0,0,1):
        raise ValueError("Requires static single-group MDL7")
    if struct.unpack_from("<10H",data,28) != (36,28,16,68,8,26,26,26,68,24):
        raise ValueError("Unknown MDL7 record sizes")
    ns,nt,nf,nv,frames=struct.unpack_from("<5I",data,72)
    if ns != 1 or frames or data[92] != 7: raise ValueError("Unsupported skin/animation")
    length=struct.unpack_from("<I",data,96)[0]
    texture=data[120:120+length].rstrip(b"\0").decode("ascii")
    start=120+length+nt*8+nf*26
    if start+nv*26 != len(data): raise ValueError("Unexpected model data")
    vertices=[struct.unpack_from("<3f",data,start+i*26) for i in range(nv)]
    if not vertices or not all(math.isfinite(n) for v in vertices for n in v): raise ValueError('Invalid model vertices')
    bounds=[(min(v[i] for v in vertices),max(v[i] for v in vertices)) for i in range(3)]
    return texture,bounds

def star(template,texture):
    _,bounds=read_model(template)
    (xmin,xmax),(ymin,ymax),(zmin,zmax)=bounds
    cx=(xmin+xmax)/2;cy=(ymin+ymax)/2;hx=(xmax-xmin)/2;hy=(ymax-ymin)/2
    if min(hx,hy,zmax-zmin)<=0:raise ValueError('Not upright scenery')
    vertices=[];uv=[];triangles=[]
    for plane in range(4):
        angle=plane*math.pi/4;dx=math.cos(angle);dy=math.sin(angle)
        # Keep the original image width wherever the original envelope permits
        # it; the perpendicular card may be slightly narrower in narrow models.
        radius=min(hy,hx/max(abs(dx),1e-12),hy/max(abs(dy),1e-12))
        corners=[(cx-dx*radius,cy-dy*radius,zmin),(cx+dx*radius,cy+dy*radius,zmin),
                 (cx+dx*radius,cy+dy*radius,zmax),(cx-dx*radius,cy-dy*radius,zmax)]
        coordinates=[(0,1),(1,1),(1,0),(0,0)]
        for front in [True,False]:
            k=len(vertices);t=len(uv);normal=(dy,-dx,0) if front else (-dy,dx,0)
            vertices.extend((*p,65535,*normal) for p in corners);uv.extend(coordinates)
            for a,b,c in [(0,1,2),(0,2,3)]:
                if not front:b,c=c,b
                triangles.append(struct.pack('<6Hi3Hi',k+a,k+b,k+c,t+a,t+b,t+c,0,0,0,0,-1))
    vertices.extend((x,y,z,65535,0,0,1) for x in bounds[0] for y in bounds[1] for z in bounds[2])
    skin=bytearray(template[92:120]);struct.pack_into('<I',skin,4,len(texture)+1)
    payload=bytes(skin)+texture.encode()+b'\0'+b''.join(struct.pack('<2f',*v) for v in uv)+b''.join(triangles)+b''.join(struct.pack('<3fH3f',*v) for v in vertices)
    header=bytearray(template[:48]);struct.pack_into('<I',header,16,92+len(payload))
    group=struct.pack('<4BI16s5I',1,0,0,0,44+len(payload),b'star',1,len(uv),len(triangles),len(vertices),0)
    return bytes(header)+group+payload


VARIANTS = {
    # Older experimental saves can contain these model names.
    'grass_002.mdl': ('grass_001.mdl', 'grass_002.dds'),
    'grass_003.mdl': ('grass_001.mdl', 'grass_003.png'),
    'desert_tree_001.mdl': ('tree_001.mdl', 'Desert_tree_001.png'),
    'tree$002.mdl': ('tree_001.mdl', 'tree_002.png'),
    'tree$003.mdl': ('tree_001.mdl', 'tree_003.png'),
    'grass$002.mdl': ('grass_001.mdl', 'grass_002.dds'),
    'grass$003.mdl': ('grass_001.mdl', 'grass_003.png'),
    'desert_tree$001.mdl': ('tree_001.mdl', 'Desert_tree_001.png'),
}
NAMES = sorted(set(MODEL_NAMES + list(VARIANTS) + ['corn_001.mdl']))
BACKUP = 'isles-original-backup/flora'


def variant(template, texture):
    old = struct.unpack_from('<I', template, 96)[0]
    data = bytearray(template[:120] + texture.encode() + b'\0' + template[120+old:])
    struct.pack_into('<I', data, 96, len(texture)+1)
    struct.pack_into('<I', data, 16, len(data))
    struct.pack_into('<I', data, 52, len(data)-48)
    return bytes(data)


def outputs(root, originals=None):
    files = {p.name.lower(): p for p in root.iterdir() if p.is_file()}
    result = {}
    originals = originals or {}
    for name in NAMES:
        source, texture = VARIANTS.get(name, (name, None))
        path = files.get(source)
        if path is None: raise ValueError('Missing scenery model: '+source)
        template = originals[path.name] if path.name in originals else path.read_bytes()
        found, _ = read_model(template)
        if texture is None: texture = found
        if texture.lower() not in files: raise ValueError('Missing scenery texture: '+texture)
        texture = files[texture.lower()].name
        actual = files[name].name if name in files else name
        original = variant(template, texture) if name in VARIANTS else template
        result[actual] = original
        result[actual[:-4]+'@.mdl'] = star(template, texture)
    return result


def valid_name(name):
    if not name.lower().endswith('.mdl') or not all(c.isascii() and (c.isalnum() or c in '_$@.') for c in name):
        raise ValueError('Invalid scenery metadata path')

def verify(root, hashes):
    for name, expected in hashes.items():
        valid_name(name)
        path = root/name
        if path.is_symlink() or not path.is_file() or digest(path.read_bytes()) != expected:
            raise ValueError('Installed scenery is missing or changed: '+name)


def prepare(root, hashes=None, restore=False):
    """Return atomic changes and hashes. Existing assets never silently overwritten."""
    hashes = hashes or {}
    saved_path = root/BACKUP/'originals.json'
    saved = json.loads(saved_path.read_text()) if saved_path.exists() else None
    if saved:
        for name in saved:
            valid_name(name)
            if (root/BACKUP/name).is_symlink(): raise ValueError('Symlink scenery backup')
    if hashes: verify(root, hashes)
    if restore:
        if not hashes: return [], {}
        if saved is None: raise ValueError('Missing original scenery backup')
        changes=[]
        for name, expected in hashes.items():
            original_hash=saved[name]
            original=(root/BACKUP/name).read_bytes() if original_hash else None
            if original is not None and digest(original)!=original_hash: raise ValueError('Changed scenery backup: '+name)
            changes.append((name,(root/name).read_bytes(),original))
        return changes, {}
    # Use immutable source backups on repeat installs. No symlinks or compiler
    # are needed, including Windows Python installations.
    originals={}
    if saved:
        for name, expected in saved.items():
            if expected:
                data=(root/BACKUP/name).read_bytes()
                if digest(data)!=expected: raise ValueError('Changed scenery backup: '+name)
                originals[name]=data
    generated=outputs(root, originals)
    changes=[];originals={}
    for name,data in generated.items():
        path=root/name
        if path.is_symlink(): raise ValueError('Symlink scenery rejected: '+name)
        before=path.read_bytes() if path.exists() else None
        if not saved:
            if ('@' in name or '$' in name) and before is not None: raise ValueError('Unmanaged star model: '+name)
            originals[name]=digest(before) if before is not None else None
            if before is not None: changes.append((BACKUP+'/'+name,None,before))
        changes.append((name,before,data))
    if saved is None:
        changes.append((BACKUP+'/originals.json',None,(json.dumps(originals,indent=2)+'\n').encode()))
    return changes, {name:digest(data) for name,data in generated.items()}
