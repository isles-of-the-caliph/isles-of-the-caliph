#!/usr/bin/env python3
"""Build the verified v1.10 runtime and experimental feature modules without a game copy."""
from pathlib import Path
import argparse, hashlib, json, subprocess, tempfile, shutil
import help_text
ROOT=Path(__file__).resolve().parents[1]
def run(*args):
    subprocess.run([str(x) for x in args],check=True)
def build():
    help_text.build_intro()
    out=ROOT/'build';out.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='isles-build-') as td:
        t=Path(td)
        flags=['gcc','-m32','-march=i686','-Os','-fno-pic','-fno-jump-tables',
            '-fno-tree-switch-conversion','-fno-pie','-fno-stack-protector',
            '-ffreestanding','-fno-asynchronous-unwind-tables','-fno-unwind-tables']
        run(*flags,'-c',ROOT/'tests/reference/controller.c','-o',t/'controller.o')
        run('as','--32',ROOT/'src/entry.S','-o',t/'entry.o')
        run('ld','-m','elf_i386','-Ttext=0x194300','-e','entry',t/'entry.o',t/'controller.o','-o',t/'controller.elf')
        sections=subprocess.check_output(['objdump','-h',str(t/'controller.elf')],text=True)
        if '.rodata' in sections or '.data ' in sections:raise ValueError('Absolute data references in controller')
        run('objcopy','-O','binary','--only-section=.text',t/'controller.elf',t/'controller.bin')
        payload=(t/'controller.bin').read_bytes()
        manifest=json.loads((ROOT/'tools/baseline.json').read_text())
        expected=bytes.fromhex(next(p['patched'] for p in manifest if p['offset']==0x194300))
        if payload!=expected:
            raise ValueError('Compiler output differs from validated v1.10; integration verification required before packaging')
        if len(payload)>=0x2300:raise ValueError('Controller exceeds reserved space')
        for name in ['mod_rules','profile_codec','mod_menu']:
            run(*flags,'-Wall','-Wextra','-Werror','-c',ROOT/'tests/reference'/f'{name}.c','-o',out/f'{name}.o')
        for name in ['controller.bin','controller.elf']:shutil.copy2(t/name,out/name)
        (out/'patches.json').write_text(json.dumps(manifest,indent=2)+'\n')
        (out/'build-info.json').write_text(json.dumps(dict(runtime='1.10',experimental_modules=['mod_rules','profile_codec','mod_menu'],
            compiler=subprocess.check_output(['gcc','--version'],text=True).splitlines()[0],
            controller_sha256=hashlib.sha256(payload).hexdigest()),indent=2)+'\n')
    print('Verified v1.10 runtime reproduced. Experimental rules compiled separately; not installed.')
def test_reference():
    with tempfile.TemporaryDirectory(prefix='isles-tests-') as td:
        t=Path(td)
        for name,sources in [('repeat',[]),('rules',['mod_rules']),('native_actions',['mod_rules','native_actions']),('profile',['mod_rules','profile_codec']),('mod_menu',['mod_rules','mod_menu','enemy_catalog'])]:
            run('cc','-std=c99','-Wall','-Wextra','-Werror','-I',ROOT/'tests/reference',
                *[ROOT/'tests/reference'/f'{s}.c' for s in sources],ROOT/'tests'/f'test_{name}.c','-o',t/name)
            run(t/name);print('PASS:',name,flush=True)
        for name in ['native_options','native_profile','native_lifecycle','native_spawn','rebind','menu','movement','interaction','stairs','enemy']:
            src=ROOT/'tests'/f'test_{name}.c'
            if name=='enemy':
                manifest=json.loads((ROOT/'tools/baseline.json').read_text())
                payload=bytes.fromhex(next(p['patched'] for p in manifest if p['offset']==0x194300))
                gate=bytes.fromhex(next(p['patched'] for p in manifest if p['offset']==0x89b84))
                (t/'test_enemy_payload.h').write_text(''.join('static const unsigned char '+n+'[]={'+','.join(map(str,b))+'};\n' for n,b in [('payload',payload),('gate',gate)]))
                shutil.copy2(src,t/src.name);src=t/src.name
            run('gcc','-m32','-Os','-fno-pie','-no-pie','-ffreestanding','-fno-stack-protector',
                '-ffunction-sections','-Wl,--gc-sections','-nostdlib','-Wl,-e,_start','-I',ROOT/'tests/reference',src,'-o',t/name)
            run(t/name);print('PASS:',name,flush=True)
def test():
    test_reference()
    from test_rust import test as test_rust
    test_rust()

if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('action',choices=['build','test']);args=p.parse_args()
    {'build':build,'test':test}[args.action]()
