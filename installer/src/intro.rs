//! Change only recognized English introduction entries, preserving encoding.
use crate::{ensure, Result};
const LEGACY_TITLE: &str = "Isles of the Caliph - QoL Mod";
const LEGACY_TAIL: &str = "rebind them in Mod Settings. Page Up/Down changes height. Arrows/Enter or mouse operate menus. Alt-Tab releases the cursor. Settings include time of day, +1 boosts and enemy spawning. Boosts add a Movement Speed Penalty: half speed for +1 minute, capped at 15 gameplay minutes. Defeat enemy types to unlock them. Complete any ending to unlock god mode.";

pub fn body(text: &str) -> Result<String> {
    ensure(
        !text.contains(';')
            && !text
                .chars()
                .any(|c| c < ' ' && !['\n', '\r', '\t'].contains(&c)),
        "Introduction contains a delimiter or control character",
    )?;
    let value = text.split_whitespace().collect::<Vec<_>>().join(" ");
    ensure(!value.is_empty(), "Introduction is empty")?;
    Ok(value)
}
pub fn update(data: &[u8], introduction: &str) -> Result<Option<Vec<u8>>> {
    let little = match data.get(..2) {
        Some([255, 254]) => true,
        Some([254, 255]) => false,
        _ => return Ok(None),
    };
    if !data.len().is_multiple_of(2) {
        return Ok(None);
    }
    let units: Vec<_> = data[2..]
        .as_chunks::<2>()
        .0
        .iter()
        .map(|v| {
            if little {
                u16::from_le_bytes([v[0], v[1]])
            } else {
                u16::from_be_bytes([v[0], v[1]])
            }
        })
        .collect();
    let Ok(text) = String::from_utf16(&units) else {
        return Ok(None);
    };
    let mut parts: Vec<String> = text.split(';').map(str::to_owned).collect();
    if parts.len() <= 295 {
        return Ok(None);
    }
    let title = parts[294].trim();
    let mod_title = title.is_empty() || title == LEGACY_TITLE;
    if !mod_title
        && !title.starts_with("You may notice that your mouse does not work here")
        && !title.starts_with("Mouse look, clickable menus and WASD enabled")
    {
        return Ok(None);
    }
    let intro = body(introduction)?;
    if mod_title {
        let other_tail = LEGACY_TAIL.replace("Boosts add a Movement Speed Penalty:", "Boosts cost");
        while parts.len() > 296 && [LEGACY_TAIL, other_tail.as_str()].contains(&parts[296].trim()) {
            parts.remove(296);
        }
    }
    for (index, value) in [(294, ""), (295, intro.as_str())] {
        let prefix = parts[index].len() - parts[index].trim_start().len();
        parts[index] = format!("{}{value}", &parts[index][..prefix]);
    }
    let mut out = data[..2].to_vec();
    for unit in parts.join(";").encode_utf16() {
        out.extend_from_slice(&if little {
            unit.to_le_bytes()
        } else {
            unit.to_be_bytes()
        });
    }
    Ok(Some(out))
}
#[cfg(test)]
mod tests {
    use super::*;
    fn encode(text: &str, little: bool) -> Vec<u8> {
        let mut out = if little {
            vec![255, 254]
        } else {
            vec![254, 255]
        };
        for unit in text.encode_utf16() {
            out.extend(if little {
                unit.to_le_bytes()
            } else {
                unit.to_be_bytes()
            });
        }
        out
    }
    #[test]
    fn preserves_encoding_other_entries_and_repairs_legacy() {
        for little in [false, true] {
            let mut entries = vec!["\r\nOther Ω 🐪".to_owned(); 300];
            entries[294] = format!("\r\n{LEGACY_TITLE}");
            entries[295] = "\r\nOld".into();
            let original = encode(&entries.join(";"), little);
            let updated = update(&original, "Hello\nworld").unwrap().unwrap();
            entries[294] = "\r\n".into();
            entries[295] = "\r\nHello world".into();
            assert_eq!(updated, encode(&entries.join(";"), little));
            assert_eq!(update(&updated, "Hello world").unwrap().unwrap(), updated);
            entries.insert(296, LEGACY_TAIL.into());
            entries.insert(
                296,
                LEGACY_TAIL.replace("Boosts add a Movement Speed Penalty:", "Boosts cost"),
            );
            assert_eq!(
                update(&encode(&entries.join(";"), little), "Hello world")
                    .unwrap()
                    .unwrap(),
                updated
            );
        }
    }
    #[test]
    fn rejects_bad_body_and_retains_custom_text() {
        for bad in ["", "bad;entry", "bad\0text"] {
            assert!(body(bad).is_err());
        }
        assert!(update(b"custom text", "hello").unwrap().is_none());
        assert!(
            update(&encode(&vec!["Custom"; 300].join(";"), true), "hello")
                .unwrap()
                .is_none()
        );
    }
}
