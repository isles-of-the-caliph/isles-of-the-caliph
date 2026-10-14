#!/usr/bin/env python3
"""Build mod-owned runtime code. Native fallback is extracted only at installation."""
from pathlib import Path
import json,struct,subprocess,tempfile,hashlib
import help_text
ROOT=Path(__file__).resolve().parents[1]
def run(*args):subprocess.run(list(map(str,args)),check=True)
def symbols(path):return {s[2]:int(s[0],16) for line in subprocess.check_output(['nm',str(path)],text=True).splitlines() if len(s:=line.split())==3}
def build():
 help_text.build_intro()
 out=ROOT/'build/runtime';out.mkdir(parents=True,exist_ok=True)
 with tempfile.TemporaryDirectory(prefix='isles-runtime-') as td:
  t=Path(td);common=['gcc','-m32','-march=i686','-Os','-DISLES_RUNTIME','-fno-jump-tables','-fno-tree-switch-conversion','-fno-stack-protector','-ffreestanding','-fno-asynchronous-unwind-tables','-fno-unwind-tables']
  run(*common,'-fno-pic','-fno-pie','-c',ROOT/'src/runtime_loader.c','-o',t/'loader.o')
  run('as','--32',ROOT/'src/runtime_entry.S','-o',t/'entry.o')
  run('ld','-m','elf_i386','-Ttext=0x196000','-e','extension_entry',t/'entry.o',t/'loader.o','-o',out/'loader.elf')
  run('objcopy','-O','binary','--only-section=.text',out/'loader.elf',out/'loader.bin')
  assert len((out/'loader.bin').read_bytes())<0x600
  sections=subprocess.check_output(['objdump','-h',str(out/'loader.elf')],text=True)
  assert '.rodata' not in sections and '.data ' not in sections
  objects=[]
  for name in ['native_runtime','controller','mod_menu','mod_rules','native_profile','profile_codec','native_actions','native_options','enemy_catalog','native_spawn']:
   obj=t/f'{name}.o';objects.append(obj)
   run(*common,'-fPIE','-fvisibility=hidden','-c',ROOT/'src'/f'{name}.c','-o',obj)
  run('ld','-m','elf_i386','-T',ROOT/'src/runtime.ld',*objects,'-o',out/'runtime.elf')
  assert 'There are no relocations' in subprocess.check_output(['readelf','-r',str(out/'runtime.elf')],text=True)
  run('objcopy','-O','binary',out/'runtime.elf',out/'runtime.raw')
  syms=symbols(out/'runtime.elf');loader=symbols(out/'loader.elf')
  raw=(out/'runtime.raw').read_bytes();data=bytearray(64)+raw
  struct.pack_into('<7I',data,0,0x49534c32,2,0,syms['isles_native_frame'],0,syms['rebind'],syms['isles_native_init'])
  struct.pack_into('<I',data,44,syms['isles_native_event'])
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
  resources=json.loads((ROOT/'tools/resource-hooks.json').read_text())
  native_patches=[]
  for p in resources:
   at=p['offset'];target=loader[p['target']]
   if 0x51e85<=at<0x55073 and p['target'].startswith('read_'):continue # native saves retain real stored resources
   if 0x194218<=at<0x19671c:native_patches.append(dict(offset=at-0x194218,target=target))
   else:manifest.append(dict(offset=at,patched=call(at,target).hex(),original_sha256=p['original_sha256']))
  (out/'native-patches.json').write_text(json.dumps(native_patches,indent=2)+'\n')
  # Loader length changes with compiler: its original range is verified against the full vanilla executable at install time.
  (out/'patches.json').write_text(json.dumps(manifest,indent=2)+'\n')
  print(f'Runtime core {len(data)} bytes; loader {len(new[0][1])} bytes. Not installed.')
if __name__=='__main__':build()
