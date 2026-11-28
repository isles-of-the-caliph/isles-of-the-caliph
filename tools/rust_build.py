"""Build the freestanding Rust adapters, without a C implementation or game SDK."""
import os
import tempfile
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
TARGET = 'i586-unknown-linux-gnu'  # x87 floating point, matching the native engine

def compile_runtime(destination, *, loader=False, modules=None, debug=False):
    command = [os.environ.get('RUSTC', 'rustc'), '--edition=2021',
               '--crate-name', 'isles_loader' if loader else 'isles_runtime',
               '--crate-type=staticlib', '--target', TARGET,
               '--remap-path-prefix', str(ROOT) + '=.',
               '-C', 'opt-level=z', '-C', 'panic=abort', '-C', 'codegen-units=1',
               '-C', 'lto=fat', '-C', 'jump-tables=no', '-C', 'relocation-model=' + ('static' if loader else 'pie')]
    if debug and not loader:
        command += ['--cfg', 'feature="debug-tools"']
    if loader:
        command += ['--cfg', 'feature="loader"']
    if modules is None:
        subprocess.run(command + [str(ROOT / 'src/lib.rs'), '-o', str(destination)], check=True, cwd=ROOT)
    else:
        # Separate module sets let native fixtures supply mocked lifecycle APIs.
        common = (ROOT / 'src/lib.rs').read_text()
        preamble = common[:common.index('#[cfg(not(feature')]
        support = common[common.index('#[panic_handler]'):]
        declarations = ''.join(f'#[path = "{ROOT / "src" / (name + ".rs")}"]\nmod {name};\n'
                               for name in ['types', 'shortcuts', *modules])
        with tempfile.TemporaryDirectory(prefix='isles-rust-fixture-') as td:
            source = Path(td) / 'fixture.rs'
            source.write_text(preamble + declarations + support)
            subprocess.run(command + ['--cfg', 'isles_test', str(source), '-o', str(destination)], check=True, cwd=ROOT)


def verify_position_independent(path):
    """Reject absolute pointers before stripping link-time relocation records.

    A final ELF with no relocation records alone proves nothing: an ordinary
    static linker can resolve an absolute pointer to the original link address.
    Every loaded reference must remain valid after the core moves in memory.
    """
    sections = subprocess.check_output(['objdump', '-h', str(path)], text=True).splitlines()
    allocated = set()
    for index, line in enumerate(sections[:-1]):
        fields = line.split()
        if len(fields) >= 7 and fields[0].isdigit() and 'ALLOC' in sections[index + 1]:
            allocated.add(fields[1])
    if allocated != {'.text', '.rodata', '.data', '.bss'}:
        raise ValueError(f'Unexpected runtime allocation sections: {allocated}')
    records = subprocess.check_output(['objdump', '-r', str(path)], text=True)
    section = None
    checked = 0
    for line in records.splitlines():
        if line.startswith('RELOCATION RECORDS FOR ['):
            section = line.split('[', 1)[1].split(']', 1)[0]
        fields = line.split()
        if section in allocated and len(fields) >= 3 and fields[1].startswith('R_386_'):
            if fields[1] not in {'R_386_PC32', 'R_386_PLT32', 'R_386_GOTOFF', 'R_386_GOTPC'}:
                raise ValueError(f'Non-relocatable runtime reference in {section}: {line}')
            checked += 1
    if not checked:
        raise ValueError('Missing link-time relocation records for runtime audit')
    subprocess.run(['objcopy', '--strip-debug', '--remove-relocations=*', str(path)], check=True)
