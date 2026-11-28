#!/usr/bin/env python3
"""Run the established C assertions against Rust implementations via their C ABI."""
from pathlib import Path
import re
import subprocess
import tempfile
from rust_build import ROOT, compile_runtime


def run(*args):
    subprocess.run([str(a) for a in args], check=True)


def test(debug=False):
    with tempfile.TemporaryDirectory(prefix='isles-rust-tests-') as td:
        out = Path(td)
        groups = [
            (['repeat'], ['repeat']),
            (['rules', 'profile', 'mod_menu', 'native_actions', 'parity'],
             ['mod_rules', 'profile_codec', 'mod_menu', 'enemy_catalog', 'native_actions']),
            (['native_options'], ['native_options']),
            (['native_profile'], ['mod_rules', 'profile_codec', 'native_profile']),
            (['native_lifecycle'], ['native_runtime', 'levers', 'inventory', 'native_options', 'mod_rules', 'enemy_catalog', 'repeat']),
            (['native_spawn'], ['native_spawn']),
            (['levers'], ['levers']),
            (['inventory'], ['inventory', 'native_runtime', 'levers', 'repeat']),
            (['rebind', 'menu', 'movement', 'interaction', 'stairs'], ['controller', 'mod_rules']),
        ]
        if debug:
            groups = [(['debug_travel'], ['debug_travel', 'mod_menu', 'mod_rules', 'enemy_catalog'])]
        for names, modules in groups:
            archive = out / (names[0] + '.a')
            compile_runtime(archive, modules=modules, debug=debug)
            for name in names:
                source = (ROOT / 'tests' / f'test_{name}.c').read_text()
                source = re.sub(r'^#include "[^"\n]+\.c"\n', '', source, flags=re.M)
                if name == 'repeat':
                    source = source.replace('#include "repeat.h"',
                        'typedef struct {unsigned last,interval;int active,target;} IslesRepeat;\n'
                        'int isles_repeat_poll(IslesRepeat *,unsigned,int,int,int,int);')
                if name in ['repeat','rules','profile','mod_menu','native_actions','parity','inventory','levers','debug_travel']:
                    source = source.replace('int main(void)', 'int test_main(void)')
                    source += '\nvoid _start(void){int code=test_main();__asm__ volatile("int $0x80"::"a"(1),"b"(code));__builtin_unreachable();}\n'
                prefix = '#define ISLES_LIFECYCLE_FIXTURE\n' if name == 'native_lifecycle' else ''
                source = prefix + '#include "rust_bridge.h"\n' + source.replace('#define V(n)', '#undef V\n#define V(n)')
                c = out / f'{name}.c'; c.write_text(source)
                extras = [ROOT / 'tests/runtime_fixture.c'] if name in ['rebind','menu','movement','interaction','stairs'] else []
                if name == 'parity':
                    reference = ROOT / 'tests/reference'
                    declarations = '\n'.join(p.read_text() for p in reference.glob('*.h'))
                    names_to_rename = set(re.findall(r'\b(isles_\w+)\s*\(', declarations))
                    flags = [f'-D{n}=reference_{n}' for n in sorted(names_to_rename)]
                    for module in modules:
                        obj = out / f'reference_{module}.o'
                        run('gcc','-m32','-Os','-ffreestanding','-fno-pie','-fno-stack-protector',
                            *flags,'-c',reference/f'{module}.c','-o',obj)
                        extras.append(obj)
                exe = out / name
                freestanding = ['-nostdlib','-Wl,-e,_start','-I',ROOT/'tests/freestanding']
                run('gcc','-m32','-Os','-DISLES_RUNTIME','-fno-pie','-no-pie','-ffreestanding',
                    '-fno-stack-protector','-ffunction-sections','-Wl,--gc-sections',
                    *freestanding,'-I',ROOT/'tests/reference','-I',ROOT/'tests',
                    c,*extras,archive,'-o',exe)
                run(exe)
                print('PASS: Rust', name, flush=True)

if __name__ == '__main__':
    import argparse
    parser = argparse.ArgumentParser()
    parser.add_argument("--debug", action="store_true")
    test(debug=parser.parse_args().debug)
