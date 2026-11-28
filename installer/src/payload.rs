//! Assemble only against the verified owner-supplied executable.
use crate::{digest, ensure, Result};
use serde::Deserialize;

pub const STREAM: usize = 0xf0a4;
const SCRIPT_SIZE: usize = 6_528_000;
const CORE: &[u8] = include_bytes!("../../build/runtime/core.bin");
// Reject stale payloads when switching flavors in the shared build directory.
const _: () = {
    let marker = u32::from_le_bytes([CORE[48], CORE[49], CORE[50], CORE[51]]);
    let expected = if cfg!(feature = "debug-tools") {
        u32::from_le_bytes(*b"DBG1")
    } else {
        0
    };
    assert!(marker == expected, "installer and mod build flavors differ");
};
pub const FLAVOR: &str = if cfg!(feature = "debug-tools") {
    "debug"
} else {
    "production"
};
const PATCHES: &[u8] = include_bytes!("../../build/runtime/patches.json");
const NATIVE_PATCHES: &[u8] = include_bytes!("../../build/runtime/native-patches.json");
const NATIVE: &[u8] = include_bytes!("../../tools/native-move.json");
pub const INTRO: &str = include_str!("../../build/runtime/introduction.txt");

#[derive(Deserialize)]
struct Patch {
    offset: usize,
    patched: String,
    original_sha256: Option<String>,
}
#[derive(Deserialize)]
struct NativePatch {
    offset: usize,
    target: u32,
}
#[derive(Deserialize)]
struct Native {
    start: usize,
    end: usize,
    sha256: String,
    relocations: Vec<[u32; 2]>,
}

fn u32_at(data: &[u8], offset: usize) -> Result<u32> {
    let bytes = data
        .get(offset..offset.checked_add(4).ok_or("Offset overflow")?)
        .ok_or("Truncated header")?;
    Ok(u32::from_le_bytes(bytes.try_into()?))
}
fn put(data: &mut [u8], offset: usize, value: usize) -> Result<()> {
    data.get_mut(offset..offset + 4)
        .ok_or("Truncated output header")?
        .copy_from_slice(&u32::try_from(value)?.to_le_bytes());
    Ok(())
}
fn hex(text: &str) -> Result<Vec<u8>> {
    ensure(
        text.len().is_multiple_of(2) && text.is_ascii(),
        "Invalid patch hex",
    )?;
    (0..text.len())
        .step_by(2)
        .map(|i| Ok(u8::from_str_radix(&text[i..i + 2], 16)?))
        .collect()
}

pub fn unpack(data: &[u8]) -> Result<Vec<u8>> {
    ensure(
        u32_at(data, STREAM - 4)? as usize == SCRIPT_SIZE,
        "Unsupported compiled-script size",
    )?;
    decode(
        data.get(STREAM..).ok_or("Truncated executable")?,
        SCRIPT_SIZE,
    )
}
fn decode(input: &[u8], expected: usize) -> Result<Vec<u8>> {
    let mut ring = [0u8; 4096];
    let mut write = 4078;
    let mut bytes = input.iter().copied();
    let mut out = Vec::with_capacity(expected);
    while out.len() < expected {
        let flags = bytes.next().ok_or("Truncated compressed script")?;
        for bit in 0..8 {
            if out.len() == expected {
                break;
            }
            if flags & (1 << bit) != 0 {
                let value = bytes.next().ok_or("Truncated literal")?;
                out.push(value);
                ring[write] = value;
                write = (write + 1) & 4095;
            } else {
                let a = bytes.next().ok_or("Truncated backreference")? as usize;
                let b = bytes.next().ok_or("Truncated backreference")? as usize;
                let pos = a | ((b & 240) << 4);
                let length = (b & 15) + 3;
                ensure(
                    out.len() + length <= expected,
                    "Compressed script exceeds declared size",
                )?;
                for k in 0..length {
                    let value = ring[(pos + k) & 4095];
                    out.push(value);
                    ring[write] = value;
                    write = (write + 1) & 4095;
                }
            }
        }
    }
    Ok(out)
}
fn pack(script: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(script.len() + script.len().div_ceil(8));
    for chunk in script.chunks(8) {
        out.push(255);
        out.extend_from_slice(chunk);
    }
    out
}

pub fn assemble(original: &[u8]) -> Result<(Vec<u8>, Vec<u8>)> {
    ensure(
        digest(original) == crate::known::ORIGINAL,
        "Requires verified vanilla executable",
    )?;
    let mut script = unpack(original)?;
    let module = module_for(&script)?;
    let patches: Vec<Patch> = serde_json::from_slice(PATCHES)?;
    let mut ranges = Vec::new();
    for patch in patches {
        let data = hex(&patch.patched)?;
        let end = patch
            .offset
            .checked_add(data.len())
            .ok_or("Patch offset overflow")?;
        ensure(
            end <= script.len() && ranges.iter().all(|&(a, b)| end <= a || patch.offset >= b),
            "Overlapping or out-of-range patches",
        )?;
        if let Some(hash) = patch.original_sha256 {
            ensure(
                digest(&script[patch.offset..end]) == hash,
                "Patch location failed verification",
            )?;
        }
        script[patch.offset..end].copy_from_slice(&data);
        ranges.push((patch.offset, end));
    }
    let mut executable = original[..STREAM].to_vec();
    executable.extend(pack(&script));
    ensure(
        unpack(&executable)? == script,
        "Patched script roundtrip failed",
    )?;
    Ok((executable, module))
}
fn module_for(script: &[u8]) -> Result<Vec<u8>> {
    ensure(
        CORE.len() >= 64
            && CORE.len() < 32768
            && u32_at(CORE, 0)? == 0x49534c32
            && u32_at(CORE, 4)? == 2
            && u32_at(CORE, 8)? == 0
            && CORE[28..44] == [0; 16],
        "Invalid distributable runtime core",
    )?;
    let meta: Native = serde_json::from_slice(NATIVE)?;
    let mut native = script
        .get(meta.start..meta.end)
        .ok_or("Invalid native routine range")?
        .to_vec();
    ensure(
        digest(&native) == meta.sha256,
        "Native movement routine mismatch",
    )?;
    let mut relocations = meta.relocations;
    for patch in serde_json::from_slice::<Vec<NativePatch>>(NATIVE_PATCHES)? {
        let end = patch.offset.checked_add(6).ok_or("Native patch overflow")?;
        native
            .get_mut(patch.offset..end)
            .ok_or("Native patch out of range")?
            .copy_from_slice(&[0xe8, 0, 0, 0, 0, 0x90]);
        relocations.push([u32::try_from(patch.offset)?, patch.target]);
    }
    ensure(relocations.len() <= 64, "Too many native relocations")?;
    for &[at, target] in &relocations {
        let at = at as usize;
        ensure(
            at + 5 <= native.len() && native[at] == 0xe8 && (0x3ab9d..0x280000).contains(&target),
            "Invalid native relocation",
        )?;
    }
    let mut data = CORE.to_vec();
    data.resize(32768, 0);
    data.extend_from_slice(&native);
    let table = data.len();
    for entry in &relocations {
        for value in entry {
            data.extend_from_slice(&value.to_le_bytes());
        }
    }
    ensure(
        data.len() <= 49152,
        "Runtime exceeds loader allocation budget",
    )?;
    let size = data.len();
    put(&mut data, 8, size)?;
    put(&mut data, 28, 32768)?;
    put(&mut data, 32, native.len())?;
    put(&mut data, 36, table)?;
    put(&mut data, 40, relocations.len())?;
    let mut hash = 2166136261u32;
    for &byte in data[..16].iter().chain(&data[20..]) {
        hash = (hash ^ u32::from(byte)).wrapping_mul(16777619);
    }
    data[16..20].copy_from_slice(&hash.to_le_bytes());
    Ok(data)
}

pub fn matches_embedded(module: &[u8]) -> bool {
    module.get(64..CORE.len()) == CORE.get(64..)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn literals_and_overlapping_backreferences() {
        assert_eq!(decode(&[1, b'a', 0xee, 0xf3], 7).unwrap(), b"aaaaaaa");
        let data: Vec<_> = (0..10000).map(|n| (n % 251) as u8).collect();
        assert_eq!(decode(&pack(&data), data.len()).unwrap(), data);
    }
    #[test]
    fn rejects_truncation_and_overrun() {
        for data in [&[][..], &[255], &[0, 0], &[0, 0, 15]] {
            assert!(decode(data, 1).is_err());
        }
        assert!(unpack(&[0; 40]).is_err());
        assert!(assemble(b"unknown executable").is_err());
    }
}
