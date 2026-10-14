#!/usr/bin/env python3
"""Build a native UI pilot and its tiny fallback loader. Does not install."""
from pathlib import Path
import subprocess,struct,tempfile,json
ROOT=Path(__file__).resolve().parents[1]
def run(*args):subprocess.run([str(x) for x in args],check=True)
def main():
    out=ROOT/'build/preview';out.mkdir(parents=True,exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='isles-native-') as td:
        t=Path(td)
        common=['gcc','-m32','-march=i686','-Os','-fno-jump-tables','-fno-tree-switch-conversion','-fno-stack-protector','-ffreestanding','-fno-asynchronous-unwind-tables','-fno-unwind-tables']
        run(*common,'-fno-pic','-fno-pie','-c',ROOT/'tests/reference/extension_loader.c','-o',t/'loader.o')
        run('as','--32',ROOT/'src/extension_entry.S','-o',t/'entry.o')
        run('ld','-m','elf_i386','-Ttext=0x196000','-e','extension_entry',t/'entry.o',t/'loader.o','-o',out/'loader.elf')
        run('objcopy','-O','binary','--only-section=.text',out/'loader.elf',out/'loader.bin')
        sections=subprocess.check_output(['objdump','-h',str(out/'loader.elf')],text=True)
        assert '.rodata' not in sections and '.data ' not in sections
        assert len((out/'loader.bin').read_bytes())<0x600
        objects=[]
        for name in ['native_preview','mod_menu','mod_rules','enemy_catalog']:
            obj=t/f'{name}.o';objects.append(obj)
            run(*common,'-fPIE','-fvisibility=hidden','-c',ROOT/'tests/reference'/f'{name}.c','-o',obj)
        run('ld','-m','elf_i386','-T',ROOT/'src/extension.ld',*objects,'-o',out/'extension.elf')
        reloc=subprocess.check_output(['readelf','-r',str(out/'extension.elf')],text=True)
        assert 'There are no relocations' in reloc,reloc
        run('objcopy','-O','binary',out/'extension.elf',out/'extension.raw')
        symbols={line.split()[2]:int(line.split()[0],16) for line in subprocess.check_output(['nm',str(out/'extension.elf')],text=True).splitlines() if len(line.split())==3}
        raw=(out/'extension.raw').read_bytes();data=bytearray(32)+raw
        assert len(data)<49152
        h=2166136261
        for v in raw:h=((h^v)*16777619)&0xffffffff
        struct.pack_into('<5I',data,0,0x49534c32,1,len(data),symbols['isles_native_frame'],h)
        (out/'isles.bin').write_bytes(data)
        (out/'symbols.json').write_text(json.dumps(symbols,indent=2)+'\n')
        print(f'Preview extension: {len(data)} bytes; loader: {(out/"loader.bin").stat().st_size} bytes. No installation performed.')
if __name__=='__main__':main()
