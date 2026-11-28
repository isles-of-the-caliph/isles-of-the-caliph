#!/usr/bin/env python3
"""Synthetic model and native code fixtures; no player assets required."""
import json, math, struct, subprocess, tempfile
from pathlib import Path
import flora_assets as flora
ROOT=Path(__file__).resolve().parents[1]

def fixtures(root):
    texture=b'Synthetic.png\0'
    data=bytearray(120)
    data[:4]=b'MDL7';struct.pack_into('<I',data,12,1)
    struct.pack_into('<10H',data,28,36,28,16,68,8,26,26,26,68,24)
    struct.pack_into('<5I',data,72,1,0,0,8,0);data[92]=7;struct.pack_into('<I',data,96,len(texture));data.extend(texture)
    for x in [-7.,7.]:
        for y in [-8.,8.]:
            for z in [-5.,27.]:data.extend(struct.pack('<3fH3f',x,y,z,65535,0,0,1))
    struct.pack_into('<I',data,16,len(data));struct.pack_into('<I',data,52,len(data)-48)
    for name in flora.NAMES:
        if name not in flora.VARIANTS:(root/name).write_bytes(data)
    for name in ['Synthetic.png']+[v[1] for v in flora.VARIANTS.values()]:(root/name).write_bytes(b'owned synthetic texture marker')

def main():
    with tempfile.TemporaryDirectory(prefix='isles-flora-check-') as td:
        root=Path(td);fixtures(root);baseline={p.name:p.read_bytes() for p in root.iterdir()}
        generated=flora.outputs(root)
        for name,data in generated.items():
            texture,bounds=flora.read_model(data)
            assert bounds==[(-7.,7.),(-8.,8.),(-5.,27.)]
            if '@' not in name:continue
            assert struct.unpack_from('<5I',data,72)==(1,32,16,40,0)
            at=120+struct.unpack_from('<I',data,96)[0]
            assert set(struct.unpack_from('<2f',data,at+i*8) for i in range(32))=={(0.,0.),(0.,1.),(1.,0.),(1.,1.)}
            vertices=at+32*8+16*26
            for i in range(4):
                a=struct.unpack_from('<3fH3f',data,vertices+i*8*26)
                b=struct.unpack_from('<3fH3f',data,vertices+(i*8+4)*26)
                assert a[:3]==b[:3] and all(abs(a[j]+b[j])<1e-6 for j in range(4,7))
        import install_runtime
        changes,hashes=flora.prepare(root);install_runtime.apply_changes(root,changes);flora.verify(root,hashes)
        again,new=flora.prepare(root,hashes);assert hashes==new
        install_runtime.apply_changes(root,again)
        damaged=next(n for n in hashes if '@' in n);saved=(root/damaged).read_bytes();(root/damaged).write_bytes(b'changed')
        try:flora.prepare(root,hashes)
        except ValueError:pass
        else:raise AssertionError('Accepted changed model')
        (root/damaged).write_bytes(saved)
        changes,_=flora.prepare(root,hashes,True);install_runtime.apply_changes(root,changes)
        assert {p.name:p.read_bytes() for p in root.iterdir() if p.is_file()}==baseline
        patches=json.loads((ROOT/'build/runtime/patches.json').read_text())
        blocks=[next(p for p in patches if p['offset']==at) for at in [0x6023b,0x195f80]]
        (root/'flora_payload.h').write_text('\n'.join('static const unsigned char flora_'+str(i)+'[]={'+','.join(map(str,bytes.fromhex(p['patched'])))+'};' for i,p in enumerate(blocks)))
        exe=root/'native'
        subprocess.run(['gcc','-m32','-Os','-fno-pie','-no-pie','-ffreestanding','-fno-stack-protector','-nostdlib','-Wl,-e,_start','-I',str(root),str(ROOT/'tests/test_flora_rotation.c'),'-o',str(exe)],check=True)
        subprocess.run([str(exe)],check=True)
    print('PASS: original geometry, star UVs/bounds, asset repeat/restore/tamper checks and native toggle transitions.')
if __name__=='__main__':main()
