//! Locate Steam installs without traversing player data or unrelated disks.
use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn quoted_tokens(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c != '"' {
            continue;
        }
        let mut token = String::new();
        while let Some(c) = chars.next() {
            match c {
                '"' => break,
                '\\' => {
                    if let Some(next) = chars.next() {
                        token.push(next);
                    }
                }
                _ => token.push(c),
            }
        }
        tokens.push(token);
    }
    tokens
}
pub fn library_paths(text: &str) -> Vec<PathBuf> {
    let tokens = quoted_tokens(text);
    let mut paths = Vec::new();
    for pair in tokens.windows(2) {
        if (pair[0] == "path" || pair[0].bytes().all(|b| b.is_ascii_digit()))
            && Path::new(&pair[1]).is_absolute()
        {
            paths.push(PathBuf::from(&pair[1]));
        }
    }
    paths
}
#[cfg(unix)]
fn config_file() -> Option<PathBuf> {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .map(|path| path.join("isles-installer/game-path"))
}
#[cfg(windows)]
fn config_file() -> Option<PathBuf> {
    env::var_os("APPDATA")
        .or_else(|| env::var_os("LOCALAPPDATA"))
        .map(|path| PathBuf::from(path).join("isles-installer/game-path"))
}
#[cfg(unix)]
fn encode_path(path: &Path) -> Vec<u8> {
    use std::os::unix::ffi::OsStrExt;
    path.as_os_str().as_bytes().to_vec()
}
#[cfg(unix)]
fn decode_path(bytes: Vec<u8>) -> Option<PathBuf> {
    use std::os::unix::ffi::OsStringExt;
    Some(std::ffi::OsString::from_vec(bytes).into())
}
#[cfg(windows)]
fn encode_path(path: &Path) -> Vec<u8> {
    use std::os::windows::ffi::OsStrExt;
    path.as_os_str()
        .encode_wide()
        .flat_map(u16::to_le_bytes)
        .collect()
}
#[cfg(windows)]
fn decode_path(bytes: Vec<u8>) -> Option<PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    if !bytes.len().is_multiple_of(2) {
        return None;
    }
    let units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .copied()
        .map(u16::from_le_bytes)
        .collect();
    Some(std::ffi::OsString::from_wide(&units).into())
}
pub fn save_path(path: &Path) -> crate::Result<()> {
    if let Some(file) = config_file() {
        fs::create_dir_all(file.parent().unwrap())?;
        crate::files::atomic(&file, &encode_path(path))?;
    }
    Ok(())
}
#[cfg(unix)]
fn steam_roots() -> Vec<PathBuf> {
    let Some(home) = env::var_os("HOME").map(PathBuf::from) else {
        return vec![];
    };
    vec![
        home.join(".local/share/Steam"),
        home.join(".steam/steam"),
        home.join(".steam/root"),
        home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
    ]
}
#[cfg(windows)]
fn steam_roots() -> Vec<PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::System::Registry::*;
    fn registry_path(key: HKEY, subkey: &str, value: &str) -> Option<PathBuf> {
        let subkey: Vec<u16> = subkey.encode_utf16().chain(Some(0)).collect();
        let value: Vec<u16> = value.encode_utf16().chain(Some(0)).collect();
        let mut size = 0;
        // Both calls use valid NUL-terminated names; the first obtains the byte
        // capacity, and the second writes only within the allocated UTF-16 buffer.
        unsafe {
            if RegGetValueW(
                key,
                subkey.as_ptr(),
                value.as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &mut size,
            ) != 0
                || size == 0
            {
                return None;
            }
            let mut data = vec![0u16; (size as usize).div_ceil(2)];
            if RegGetValueW(
                key,
                subkey.as_ptr(),
                value.as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                data.as_mut_ptr().cast(),
                &mut size,
            ) != 0
            {
                return None;
            }
            let end = data.iter().position(|c| *c == 0).unwrap_or(data.len());
            let path = PathBuf::from(std::ffi::OsString::from_wide(&data[..end]));
            path.is_absolute().then_some(path)
        }
    }
    let mut roots: Vec<PathBuf> = [
        registry_path(HKEY_CURRENT_USER, r"Software\Valve\Steam", "SteamPath"),
        registry_path(
            HKEY_LOCAL_MACHINE,
            r"SOFTWARE\WOW6432Node\Valve\Steam",
            "InstallPath",
        ),
        registry_path(HKEY_LOCAL_MACHINE, r"SOFTWARE\Valve\Steam", "InstallPath"),
    ]
    .into_iter()
    .flatten()
    .collect();
    for name in ["ProgramFiles(x86)", "ProgramFiles", "ProgramW6432"] {
        if let Some(path) = env::var_os(name) {
            roots.push(PathBuf::from(path).join("Steam"));
        }
    }
    roots
}
pub fn discover() -> Option<PathBuf> {
    if let Some(path) = config_file()
        .and_then(|p| fs::read(p).ok())
        .and_then(decode_path)
    {
        if path.join("RPG_001.exe").is_file() {
            return Some(path);
        }
    }
    discover_in(&steam_roots())
}
fn discover_in(roots: &[PathBuf]) -> Option<PathBuf> {
    let mut libraries = roots.to_vec();
    for root in roots {
        for file in ["steamapps/libraryfolders.vdf", "config/libraryfolders.vdf"] {
            if let Ok(text) = fs::read_to_string(root.join(file)) {
                libraries.extend(library_paths(&text));
            }
        }
    }
    for root in libraries {
        let path = root.join("steamapps/common/Islands of the Caliph");
        if path.join("RPG_001.exe").is_file() {
            return Some(path.canonicalize().unwrap_or(path));
        }
    }
    None
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_secondary_library_with_spaces_and_unicode() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("Steam");
        let extra = temp.path().join("Other disk Ω");
        let game = extra.join("steamapps/common/Islands of the Caliph");
        fs::create_dir_all(&game).unwrap();
        fs::write(game.join("RPG_001.exe"), b"fixture").unwrap();
        fs::create_dir_all(root.join("steamapps")).unwrap();
        fs::write(
            root.join("steamapps/libraryfolders.vdf"),
            format!(
                r#""libraryfolders" {{ "1" {{ "path" "{}" }} }}"#,
                extra.display().to_string().replace('\\', "\\\\")
            ),
        )
        .unwrap();
        assert_eq!(discover_in(&[root]), Some(game.canonicalize().unwrap()));
    }
    #[test]
    #[cfg(unix)]
    fn supports_legacy_library_format_and_ignores_relative_paths() {
        assert_eq!(
            library_paths(r#""1" "/games/Steam Library" "path" "relative" "2" "/other""#),
            vec![
                PathBuf::from("/games/Steam Library"),
                PathBuf::from("/other")
            ]
        );
    }
}

#[cfg(all(test, windows))]
mod windows_tests {
    use super::*;
    #[test]
    fn reads_windows_libraries_and_roundtrips_unicode_paths() {
        let path = PathBuf::from(r"D:\Steam Library Ω\Islands");
        assert_eq!(
            library_paths(r#""path" "D:\\Steam Library Ω\\Islands" "2" "relative""#),
            vec![path.clone()]
        );
        assert_eq!(decode_path(encode_path(&path)), Some(path));
        assert!(decode_path(vec![0]).is_none());
    }
}
