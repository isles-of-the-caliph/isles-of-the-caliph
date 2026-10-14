#!/usr/bin/env python3
from pathlib import Path
import subprocess,tempfile
ROOT=Path(__file__).resolve().parents[1]
def main():
    subprocess.run(['python3',str(ROOT/'tools/build_preview.py')],check=True)
    payload=(ROOT/'build/preview/isles.bin').read_bytes()
    with tempfile.TemporaryDirectory(prefix='isles-preview-test-') as td:
        t=Path(td)
        (t/'preview_payload.h').write_text('static const unsigned char preview_payload[]={'+','.join(map(str,payload))+'};\n')
        exe=t/'test'
        subprocess.run(['gcc','-m32','-Os','-fno-pie','-no-pie','-ffreestanding','-fno-stack-protector','-nostdlib','-Wl,-e,_start',
            '-I',str(ROOT/'tests/reference'),'-I',str(t),str(ROOT/'tests/test_extension.c'),'-o',str(exe)],check=True)
        subprocess.run([str(exe)],check=True)
    print('PASS: real extension relocation, RX/RW split, menu open/close, previous menu restore, missing/corrupt module fallback.')
if __name__=='__main__':main()
