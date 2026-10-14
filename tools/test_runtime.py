#!/usr/bin/env python3
"""Exercise compiled runtime against an isolated engine fixture, without a game copy."""
from pathlib import Path
import struct,json,subprocess,tempfile
from build_runtime import build,ROOT

def main():
 build();out=ROOT/'build/runtime'
 data=bytearray((out/'core.bin').read_bytes());data.extend(bytes(32768-len(data)))
 # Private mock for native move_me; no original game bytes are embedded.
 native=bytearray(0x2504);native[0]=0x55;native[4]=0xe8;native[12:14]=b'\x81\xeb';data.extend(native)
 struct.pack_into('<4I',data,28,32768,len(native),len(data),0);struct.pack_into('<I',data,8,len(data))
 h=2166136261
 for b in data[:16]+data[20:]:h=((h^b)*16777619)&0xffffffff
 struct.pack_into('<I',data,16,h)
 with tempfile.TemporaryDirectory(prefix='isles-runtime-test-') as td:
  t=Path(td);(t/'preview_payload.h').write_text('static const unsigned char preview_payload[]={'+','.join(map(str,data))+'};\n')
  syms=json.loads((out/'symbols.json').read_text());(t/'runtime_symbols.h').write_text('\n'.join(f'#define R_{name} {syms[name]}' for name in ['profile','menu'])+'\n')
  exe=t/'test'
  subprocess.run(['gcc','-m32','-Os','-fno-pie','-no-pie','-ffreestanding','-fno-stack-protector','-nostdlib','-Wl,-e,_start','-I',str(ROOT/'src'),'-I',str(t),str(ROOT/'tests/test_runtime.c'),'-o',str(exe)],check=True)
  subprocess.run([str(exe)],check=True)
  payload=(out/'loader.bin').read_bytes();syms=json.loads((out/'loader-symbols.json').read_text())
  (t/'resource_payload.h').write_text('static const unsigned char resource_payload[] __attribute__((aligned(4096)))={'+','.join(map(str,payload))+'};\n'+ '\n'.join(f'#define R_{k} {v-0x196000}' for k,v in syms.items()))
  subprocess.run(['gcc','-m32','-Os','-fno-pie','-no-pie','-ffreestanding','-fno-stack-protector','-nostdlib','-Wl,-e,_start','-I',str(t),str(ROOT/'tests/test_resource_hooks.c'),'-o',str(exe)],check=True)
  subprocess.run([str(exe)],check=True)
  for name in ['rebind','menu','movement','interaction','stairs']:
   subprocess.run(['gcc','-m32','-Os','-DISLES_RUNTIME','-fno-pie','-no-pie','-ffreestanding','-fno-stack-protector','-ffunction-sections','-Wl,--gc-sections','-nostdlib','-Wl,-e,_start','-I',str(ROOT/'src'),str(ROOT/'tests'/f'test_{name}.c'),str(ROOT/'tests/runtime_fixture.c'),str(ROOT/'src/mod_rules.c'),'-o',str(exe)],check=True)
   subprocess.run([str(exe)],check=True)
 print('PASS: controller/input/collision regressions with runtime settings enabled.')
 print('PASS: native resource hooks preserve flags, prevent consumption and lethal HP writes, expose unlimited values and halve native movement speed.')
 print('PASS: compiled runtime relocation, immediate settings, slider drag and shortcut capture, fractional boost, accelerating boost repeat, current clock default, active/paused/expired timer, new-game reset and loader fallback.')
if __name__=='__main__':main()
