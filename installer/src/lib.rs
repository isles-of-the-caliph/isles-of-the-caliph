//! Native Windows/Linux installer. Embedded inputs contain only mod-owned data.
pub mod discovery;
mod files;
mod flora;
mod intro;
mod known;
mod payload;
mod process;
pub mod status;
use files::{optional, Change};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn ensure(condition: bool, message: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(message.into())
    }
}
fn digest(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}
const MENU_FILE: &str = "isles-menu.png";
const MENU_ART: &[u8] = include_bytes!("../../assets/isles-menu.png");
const BACKUP: &str = "isles-original-backup";
const HELP: &str = "strings/English/Strings_Menu.txt";
const HELP_BACKUP: &str = "isles-original-backup/Strings_Menu.txt";
const BACKUPS: &[&str] = &[
    "isles-original-backup/RPG_001.exe",
    "caliph-controls-original-backup/RPG_001.exe",
    "mouse-look-mod/backups/RPG_001.exe",
];
#[derive(Deserialize, Serialize)]
struct State {
    version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    menu_sha256: Option<String>,
    executable_sha256: String,
    module_sha256: String,
    #[serde(default)]
    help_sha256: Option<String>,
    #[serde(default)]
    flora_sha256: flora::Hashes,
    #[serde(default)]
    build_flavor: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    experiment: Option<String>,
}
impl State {
    fn validate(&self) -> Result<()> {
        for hash in [&self.executable_sha256, &self.module_sha256]
            .into_iter()
            .chain(self.help_sha256.iter())
            .chain(self.menu_sha256.iter())
        {
            ensure(
                hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()),
                "Invalid installed.json checksum",
            )?;
        }
        Ok(())
    }
}
fn original_for(root: &Path, current: &[u8]) -> Result<Vec<u8>> {
    if digest(current) == known::ORIGINAL {
        return Ok(current.to_vec());
    }
    for name in BACKUPS {
        files::no_symlinks(root, name)?;
        if let Some(data) = optional(&root.join(name))? {
            ensure(
                digest(&data) == known::ORIGINAL,
                &format!("Original backup failed verification: {name}"),
            )?;
            return Ok(data);
        }
    }
    Err("A verified original executable backup is required to upgrade or restore".into())
}
pub fn manage(action: &str, root: &Path) -> Result<()> {
    ensure(
        ["install", "check", "restore"].contains(&action),
        "Unknown installer action",
    )?;
    for name in [
        "RPG_001.exe",
        "isles.bin",
        HELP,
        HELP_BACKUP,
        MENU_FILE,
        "isles-original-backup/installed.json",
        "isles-original-backup/installer.lock",
    ] {
        files::no_symlinks(root, name)?;
    }
    let game = root.join("RPG_001.exe");
    let module = root.join("isles.bin");
    let backup = root.join(BACKUP);
    let state_path = backup.join("installed.json");
    let current = fs::read(&game)?;
    let current_hash = digest(&current);
    let previous_state = optional(&state_path)?;
    let state: Option<State> = previous_state
        .as_deref()
        .map(serde_json::from_slice)
        .transpose()?;
    if let Some(state) = &state {
        state.validate()?;
    }
    ensure(
        current_hash == known::ORIGINAL
            || known::LEGACY.contains(&current_hash.as_str())
            || state
                .as_ref()
                .is_some_and(|s| s.executable_sha256 == current_hash),
        "Unknown executable; no files changed. Requires Steam build 20356265 / game 1.3.4",
    )?;
    let previous_module = optional(&module)?;
    let module_verified = state
        .as_ref()
        .zip(previous_module.as_ref())
        .is_some_and(|(s, data)| s.module_sha256 == digest(data));
    if action == "check" {
        if state
            .as_ref()
            .is_some_and(|s| s.executable_sha256 == current_hash)
        {
            ensure(module_verified,"Installed runtime is missing or changed. Close the game, move a changed isles.bin aside, then reinstall")?;
            flora::verify(root, &state.as_ref().unwrap().flora_sha256)?;
            println!("Isles of the Caliph installed; executable, runtime and scenery verified.");
        } else {
            println!("Supported game/control mod. Isles runtime is not installed.");
        }
        return Ok(());
    }
    process::require_closed(&game)?;
    ensure(
        previous_module.is_none() || module_verified,
        "Unrecognized isles.bin; no files changed",
    )?;
    let original = original_for(root, &current)?;
    let previous_help = optional(&root.join(HELP))?;
    let mut changes = Vec::new();
    let mut backups = Vec::new();
    ensure(
        !state.as_ref().is_some_and(|s| s.experiment.is_some()),
        "Experimental scenery requires migration to original models before normal installation",
    )?;
    let empty = flora::Hashes::new();
    let hashes = if current_hash != known::ORIGINAL {
        state.as_ref().map_or(&empty, |s| &s.flora_sha256)
    } else {
        &empty
    };
    let (flora_changes, flora_hashes) = flora::prepare(root, hashes, action == "restore")?;
    changes.extend(flora_changes);

    let menu_path = root.join(MENU_FILE);
    let menu = optional(&menu_path)?;
    // Restore keeps installed.json. Only an active install can own the image.
    let owned = state.as_ref().is_some_and(|s| {
        s.executable_sha256 == current_hash
            && s.menu_sha256
                .as_ref()
                .is_some_and(|hash| menu.as_deref().is_some_and(|bytes| digest(bytes) == *hash))
    });
    let mut menu_sha256 = None;
    if action == "restore" && owned {
        changes.push(Change {
            path: menu_path,
            before: menu,
            after: None,
        });
    } else if action == "install" && (menu.is_none() || owned) {
        menu_sha256 = Some(digest(MENU_ART));
        if menu.as_deref() != Some(MENU_ART) {
            changes.push(Change {
                path: menu_path,
                before: menu,
                after: Some(MENU_ART.to_vec()),
            });
        }
    }

    if action == "restore" {
        changes.push(Change {
            path: game,
            before: Some(current),
            after: Some(original),
        });
        if previous_module.is_some() {
            changes.push(Change {
                path: module,
                before: previous_module,
                after: None,
            });
        }
        if let Some(expected) = state.as_ref().and_then(|s| s.help_sha256.as_ref()) {
            if let (Some(help), Some(saved)) = (&previous_help, optional(&root.join(HELP_BACKUP))?)
            {
                if digest(help) == *expected {
                    changes.push(Change {
                        path: root.join(HELP),
                        before: previous_help,
                        after: Some(saved),
                    });
                } else {
                    println!("Independently edited help text retained.");
                }
            }
        }
    } else {
        let (executable, runtime) = payload::assemble(&original)?;
        let updated_help = previous_help
            .as_deref()
            .map(|data| intro::update(data, payload::INTRO))
            .transpose()?
            .flatten();
        if previous_help.is_some() && updated_help.is_none() {
            println!("Unrecognized/custom English introduction retained.");
        }
        let metadata = State {
            version: env!("CARGO_PKG_VERSION").into(),
            menu_sha256,
            flora_sha256: flora_hashes,
            build_flavor: payload::FLAVOR.into(),
            experiment: None,
            executable_sha256: digest(&executable),
            module_sha256: digest(&runtime),
            help_sha256: updated_help.as_deref().map(digest),
        };
        let mut json = serde_json::to_vec_pretty(&metadata)?;
        json.push(b'\n');
        files::no_symlinks(root, BACKUPS[0])?;
        let saved = optional(&backup.join("RPG_001.exe"))?;
        if let Some(saved) = &saved {
            ensure(
                digest(saved) == known::ORIGINAL,
                "Original backup failed verification; no files changed",
            )?;
        }
        if saved.is_none() {
            backups.push(Change {
                path: backup.join("RPG_001.exe"),
                before: None,
                after: Some(original),
            });
        }
        if updated_help.is_some() && optional(&root.join(HELP_BACKUP))?.is_none() {
            backups.push(Change {
                path: root.join(HELP_BACKUP),
                before: None,
                after: previous_help.clone(),
            });
        }
        changes.push(Change {
            path: module,
            before: previous_module,
            after: Some(runtime),
        });
        changes.push(Change {
            path: game,
            before: Some(current),
            after: Some(executable),
        });
        if let Some(help) = updated_help {
            changes.push(Change {
                path: root.join(HELP),
                before: previous_help,
                after: Some(help),
            });
        }
        changes.push(Change {
            path: state_path,
            before: previous_state,
            after: Some(json),
        });
    }
    // Persistent lock file avoids unlink/recreate races between native installers.
    fs::create_dir_all(&backup)?;
    let lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(backup.join("installer.lock"))?;
    lock.try_lock()
        .map_err(|_| "Another installer is using this game directory")?;
    // A game may have launched while the patch was being assembled.
    process::require_closed(&root.join("RPG_001.exe"))?;
    // Retain verified backups even if later installation or rollback fails.
    files::transaction(&backups)?;
    fs::create_dir_all(root.join("isles-original-backup/flora"))?;
    files::transaction(&changes)?;
    if action == "restore" {
        println!("Original executable restored. Player saves and mod profiles retained.");
    } else {
        println!("Isles of the Caliph installed. Launch normally; F6 opens Mod Settings after loading a save.");
    }
    Ok(())
}
