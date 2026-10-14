#!/usr/bin/env python3
"""Stage an integration build against a verified game copy. Never installs it."""
from pathlib import Path
import argparse,json,struct
import install
ROOT=Path(__file__).resolve().parents[1]
def module_for(script,core):
 meta=json.loads((ROOT/'tools/native-move.json').read_text())
 native=bytearray(script[meta['start']:meta['end']])
 if install.digest(native)!=meta['sha256']:raise ValueError('Native movement routine mismatch')
 relocations=list(meta['relocations'])
 for patch in json.loads((ROOT/'build/runtime/native-patches.json').read_text()):
  at=patch['offset'];native[at:at+6]=b'\xe8'+bytes(4)+b'\x90'
  relocations.append([at,patch['target']])
 data=bytearray(core)
 if len(data)>=32768:raise ValueError('Runtime overlaps native fallback')
 data.extend(bytes(32768-len(data)));data.extend(native)
 table=len(data)
 for at,target in relocations:data.extend(struct.pack('<II',at,target))
 struct.pack_into('<4I',data,28,32768,len(native),table,len(relocations))
 struct.pack_into('<I',data,8,len(data))
 h=2166136261
 for byte in data[:16]+data[20:]:h=((h^byte)*16777619)&0xffffffff
 struct.pack_into('<I',data,16,h)
 assert len(data)<=49152
 return bytes(data)
def stage(original,out):
 if install.digest(original)!=install.ORIGINAL_SHA256:raise ValueError('Requires verified vanilla executable')
 script=install.unpack(original);native=module_for(script,(ROOT/'build/runtime/core.bin').read_bytes())
 manifest=json.loads((ROOT/'build/runtime/patches.json').read_text());ranges=[]
 for p in manifest:
  at=p['offset'];data=bytes.fromhex(p['patched']);end=at+len(data)
  assert end<=len(script) and all(end<=a or at>=b for a,b in ranges),'Overlapping patches'
  expected=p.get('original_sha256')
  if expected and install.digest(script[at:end])!=expected:raise ValueError(f'Unexpected bytes at {at:x}')
  ranges.append((at,end));script[at:end]=data
 result=original[:install.STREAM]+install.pack_literals(script)
 out.mkdir(parents=True,exist_ok=True)
 (out/'RPG_001.exe').write_bytes(result);(out/'isles.bin').write_bytes(native)
 (out/'stage-info.json').write_text(json.dumps(dict(status='INTEGRATION TEST ONLY',executable_sha256=install.digest(result),module_sha256=install.digest(native)),indent=2)+'\n')
 print('Integration build staged (not installed):',out)
if __name__=='__main__':
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('vanilla',type=Path);p.add_argument('output',type=Path)
 a=p.parse_args()
 if (a.output/'RPG_001.exe').exists():p.error('Output must not already contain a game executable')
 stage(a.vanilla.read_bytes(),a.output)
