#!/usr/bin/env python3
"""Build mod-owned runtime code. Native fallback is extracted only at installation."""
from pathlib import Path
import argparse,json,struct,subprocess,tempfile,hashlib
import help_text
from rust_build import compile_runtime, verify_position_independent
ROOT=Path(__file__).resolve().parents[1]
def run(*args):subprocess.run(list(map(str,args)),check=True)
def symbols(path):return {s[2]:int(s[0],16) for line in subprocess.check_output(['nm',str(path)],text=True).splitlines() if len(s:=line.split())==3}
def build(debug=False):
 help_text.build_intro()
 out=ROOT/'build/runtime';out.mkdir(parents=True,exist_ok=True)
 with tempfile.TemporaryDirectory(prefix='isles-runtime-') as td:
  t=Path(td)
  compile_runtime(out/'loader.a', loader=True)
  run('as','--32',ROOT/'src/runtime_entry.S','-o',t/'entry.o')
  run('ld','-m','elf_i386','-Ttext=0x196000','-e','extension_entry','--gc-sections','-u','runtime_rebind',t/'entry.o',out/'loader.a','-o',out/'loader.elf')
  run('objcopy','-O','binary','--only-section=.text',out/'loader.elf',out/'loader.bin')
  assert len((out/'loader.bin').read_bytes())<0x600
  sections=subprocess.check_output(['objdump','-h',str(out/'loader.elf')],text=True)
  assert '.rodata' not in sections and '.data ' not in sections
  compile_runtime(t/'runtime.a', debug=debug)
  run('ld','-m','elf_i386','--gc-sections','--exclude-libs','ALL','--emit-relocs','-u','isles_native_init','-u','isles_native_event','-u','rebind','-Map='+str(out/'runtime.map'),'-T',ROOT/'src/runtime.ld',t/'runtime.a','-o',out/'runtime.elf')
  verify_position_independent(out/'runtime.elf')
  assert 'There are no relocations' in subprocess.check_output(['readelf','-r',str(out/'runtime.elf')],text=True)
  run('objcopy','-O','binary',out/'runtime.elf',out/'runtime.raw')
  syms=symbols(out/'runtime.elf');loader=symbols(out/'loader.elf')
  for name in ['profile','menu']:
   syms[name]=next(value for symbol,value in syms.items() if symbol.endswith(f'{len(name)}{name}'))
  raw=(out/'runtime.raw').read_bytes();data=bytearray(64)+raw
  struct.pack_into('<7I',data,0,0x49534c32,2,0,syms['isles_native_frame'],0,syms['rebind'],syms['isles_native_init'])
  struct.pack_into('<I',data,44,syms['isles_native_event'])
  if debug:data[48:52]=b'DBG1'
  assert len(data)<32768
  (out/'core.bin').write_bytes(data)
  (out/'loader-symbols.json').write_text(json.dumps(loader,indent=2)+'\n')
  (out/'symbols.json').write_text(json.dumps(syms,indent=2)+'\n')
  manifest=json.loads((ROOT/'tools/baseline.json').read_text())
  controller=next(p for p in manifest if p['offset']==0x194300);payload=bytearray.fromhex(controller['patched'])
  # Only the eight verified binding-wrapper call sites use this target.
  changed=0
  for at in range(0,0xe3):
   if payload[at]==0xe8 and 0x194300+at+5+struct.unpack_from('<i',payload,at+1)[0]==0x195662:
    struct.pack_into('<i',payload,at+1,loader['runtime_rebind']-(0x194300+at+5));changed+=1
  assert changed==8
  controller['patched']=payload.hex()
  def call(at,target,n=6):return b'\xe8'+struct.pack('<i',target-at-5)+b'\x90'*(n-5)
  meta=json.loads((ROOT/'tools/native-move.json').read_text())
  for p in manifest:
   if p['offset']==0x194218:
    p['patched']=(b'\xe9'+struct.pack('<i',loader['native_move_gate']-0x194218-5)).hex();p['original_sha256']=meta['patch_hashes'][str(p['offset'])]
   if p['offset']==0x1f5dd5:p['patched']=call(0x1f5dd5,loader['extension_entry'],7).hex()
  # Spare original bytes are restored from the verified vanilla backup, never distributed.
  new=[(0x196000,(out/'loader.bin').read_bytes()),(0x1966c0,bytes(48)),
       (0x54fb5,call(0x54fb5,loader['event_save'])),(0x59775,call(0x59775,loader['event_load'])),(0x156c0b,call(0x156c0b,loader['event_new'])),(0x13e943,call(0x13e943,loader['event_ending'])),(0x56ac4,call(0x56ac4,loader['event_load_begin'])),(0x8286d,call(0x8286d,loader['event_defeat'],5))]
  for at,value in new:manifest.append(dict(offset=at,patched=value.hex(),original_sha256=meta['patch_hashes'].get(str(at))))
  for at,target,original in [(0x17ad5d,'options_apply','e8693b0c00'),
                              (0x23f9f5,'options_apply','e8d1eeffff'),
                              (0x23de30,'options_updates','8b8364950200')]:
   manifest.append(dict(offset=at,patched=call(at,loader[target],len(bytes.fromhex(original))).hex(),
                        original_sha256=hashlib.sha256(bytes.fromhex(original)).hexdigest()))
  original=bytes.fromhex('e8b866ffff')
  manifest.append(dict(offset=0x14567b,patched=call(0x14567b,loader['lever_approach'],5).hex(),
                       original_sha256=hashlib.sha256(original).hexdigest()))
  # Gate interaction distance before native side effects (doors 4.5, others 8).
  original=bytes.fromhex('898560010000')
  manifest.append(dict(offset=0x13fa33,patched=call(0x13fa33,loader['interaction_reach'],6).hex(),
                       original_sha256=hashlib.sha256(original).hexdigest()))
  # History destinations can retain Unicode state after an ANSI message.
  for at in [0x1fe0ae,0x1fe21a,0x1fe242,0x1fe26a,0x1fe292]:
   original=bytes.fromhex('8b8364950200ffd0')
   manifest.append(dict(offset=at,patched=call(at,loader['message_copy'],8).hex(),
                        original_sha256=hashlib.sha256(original).hexdigest()))
  resources=json.loads((ROOT/'tools/resource-hooks.json').read_text())
  native_patches=[]
  for p in resources:
   at=p['offset'];target=loader[p['target']]
   if 0x51e85<=at<0x55073 and p['target'].startswith('read_'):continue # native saves retain real stored resources
   if 0x194218<=at<0x19671c:native_patches.append(dict(offset=at-0x194218,target=target))
   else:manifest.append(dict(offset=at,patched=call(at,target).hex(),original_sha256=p['original_sha256']))
  run('as','--32',ROOT/'src/flora_rotation.S','-o',t/'flora.o')
  run('ld','-m','elf_i386','-Ttext=0x6023b','--section-start=.rodata=0x195f80','-e','flora_rotation',t/'flora.o','-o',t/'flora.elf')
  flora=json.loads((ROOT/'tools/flora-hooks.json').read_text())
  for offset,section,limit in [(0x6023b,'.text',292),(0x195f80,'.rodata',128)]:
   run('objcopy','-O','binary','--only-section='+section,t/'flora.elf',t/'flora.bin')
   block=(t/'flora.bin').read_bytes();assert len(block)<=limit
   patch=next(p for p in flora if p['offset']==offset)
   patch['patched']=block.ljust(limit,b'\0').hex();del patch['length']
  assert 0x194300+len(bytes.fromhex(controller['patched']))<=0x195f80
  manifest.extend(flora)
  (out/'native-patches.json').write_text(json.dumps(native_patches,indent=2)+'\n')
  # Loader length changes with compiler: its original range is verified against the full vanilla executable at install time.
  (out/'patches.json').write_text(json.dumps(manifest,indent=2)+'\n')
  print(f'Runtime core {len(data)} bytes; loader {len(new[0][1])} bytes. Not installed.')
if __name__=='__main__':
 p=argparse.ArgumentParser(description=__doc__)
 p.add_argument('--debug',action='store_true',help='Include developer-only F6 travel tools')
 args=p.parse_args()
 import build_shell
 build_shell.enter()
 build(debug=args.debug)
