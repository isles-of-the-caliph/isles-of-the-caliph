//! Read-only running-game guard; never stops a process or injects input.
use crate::{ensure, Result};
use std::path::Path;

#[cfg(target_os = "linux")]
pub fn require_closed(game: &Path) -> Result<()> {
    use std::fs;
    let target = game.canonicalize()?;
    let target = target.to_string_lossy();
    for entry in fs::read_dir("/proc")? {
        let entry = entry?;
        if !entry
            .file_name()
            .to_string_lossy()
            .bytes()
            .all(|b| b.is_ascii_digit())
        {
            continue;
        }
        let dir = entry.path();
        if fs::read_to_string(dir.join("comm"))
            .unwrap_or_default()
            .trim()
            != "RPG_001.exe"
        {
            continue;
        }
        // Wine/Proton maps the Windows executable rather than using it as /proc/exe.
        let maps = fs::read_to_string(dir.join("maps")).map_err(|e| {
            format!("Cannot inspect running RPG_001.exe: {e}. Close the game first.")
        })?;
        ensure(
            !maps.lines().any(|line| {
                line.ends_with(target.as_ref()) || line.ends_with(&format!("{target} (deleted)"))
            }),
            "Close this game before installing or restoring",
        )?;
    }
    Ok(())
}

#[cfg(windows)]
pub fn require_closed(game: &Path) -> Result<()> {
    use std::mem::{size_of, zeroed};
    use windows_sys::Win32::{
        Foundation::{CloseHandle, INVALID_HANDLE_VALUE},
        System::{
            Diagnostics::ToolHelp::{
                CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
                TH32CS_SNAPPROCESS,
            },
            Threading::{
                OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
            },
        },
    };
    fn normalized(path: &Path) -> String {
        path.to_string_lossy()
            .trim_start_matches(r"\\?\")
            .replace('/', "\\")
            .to_lowercase()
    }
    let target = normalized(&game.canonicalize()?);
    // SAFETY: all handles are checked and closed; API buffers have their declared sizes.
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        ensure(
            snapshot != INVALID_HANDLE_VALUE,
            "Cannot enumerate processes; close the game and retry",
        )?;
        let result = (|| -> Result<()> {
            let mut entry: PROCESSENTRY32W = zeroed();
            entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;
            let mut has_entry = Process32FirstW(snapshot, &mut entry);
            while has_entry != 0 {
                let end = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                if String::from_utf16_lossy(&entry.szExeFile[..end])
                    .eq_ignore_ascii_case("RPG_001.exe")
                {
                    let process =
                        OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, entry.th32ProcessID);
                    ensure(
                        !process.is_null(),
                        "Cannot inspect running RPG_001.exe; close the game first",
                    )?;
                    let mut buffer = vec![0u16; 32768];
                    let mut size = buffer.len() as u32;
                    let ok = QueryFullProcessImageNameW(process, 0, buffer.as_mut_ptr(), &mut size);
                    CloseHandle(process);
                    ensure(
                        ok != 0,
                        "Cannot locate running RPG_001.exe; close the game first",
                    )?;
                    let path = String::from_utf16(&buffer[..size as usize])?;
                    ensure(
                        normalized(Path::new(&path)) != target,
                        "Close this game before installing or restoring",
                    )?;
                }
                has_entry = Process32NextW(snapshot, &mut entry);
            }
            Ok(())
        })();
        CloseHandle(snapshot);
        result
    }
}
#[cfg(not(any(windows, target_os = "linux")))]
pub fn require_closed(_: &Path) -> Result<()> {
    Err("This installer supports Windows and Linux".into())
}
