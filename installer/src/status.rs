//! Read-only status shared by the native interface and tests.
use crate::{digest, files, known, original_for, payload, process, Result, State, BACKUP};
use std::{fs, path::Path};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Missing,
    Original,
    Legacy,
    Patched,
    Update,
    Repair,
    Blocked,
}
#[derive(Clone, Debug)]
pub struct Status {
    pub kind: Kind,
    pub detail: String,
    pub can_patch: bool,
    pub can_unpatch: bool,
    pub running: bool,
}
impl Status {
    pub fn missing() -> Self {
        Self {
            kind: Kind::Missing,
            detail: "Choose the folder containing RPG_001.exe.".into(),
            can_patch: false,
            can_unpatch: false,
            running: false,
        }
    }
    pub fn blocked(detail: impl Into<String>) -> Self {
        Self {
            kind: Kind::Blocked,
            detail: detail.into(),
            can_patch: false,
            can_unpatch: false,
            running: false,
        }
    }
    pub fn label(&self) -> &'static str {
        match self.kind {
            Kind::Missing => "GAME NOT FOUND",
            Kind::Original => "NOT PATCHED",
            Kind::Legacy => "OLDER MOD FOUND",
            Kind::Patched => "PATCHED",
            Kind::Update => "UPDATE AVAILABLE",
            Kind::Repair => "RUNTIME MISSING",
            Kind::Blocked => "FILES NEED ATTENTION",
        }
    }
}
pub fn inspect(root: &Path) -> Result<Status> {
    for name in [
        "RPG_001.exe",
        "isles.bin",
        "isles-original-backup/installed.json",
    ] {
        files::no_symlinks(root, name)?;
    }
    let Some(current) = files::optional(&root.join("RPG_001.exe"))? else {
        return Ok(Status::missing());
    };
    let hash = digest(&current);
    let state: Option<State> = files::optional(&root.join(BACKUP).join("installed.json"))?
        .as_deref()
        .map(serde_json::from_slice)
        .transpose()?;
    if let Some(state) = &state {
        state.validate()?;
    }
    let module = files::optional(&root.join("isles.bin"))?;
    if let Some(module) = &module {
        if !state
            .as_ref()
            .is_some_and(|s| s.module_sha256 == digest(module))
        {
            return Ok(Status::blocked(
                "The runtime file has changed. Move isles.bin aside before reinstalling.",
            ));
        }
    }
    let (kind, detail) = if hash == known::ORIGINAL {
        (
            Kind::Original,
            "Original game verified. Ready to install Isles of the Caliph.",
        )
    } else if state.as_ref().is_some_and(|s| s.executable_sha256 == hash) {
        match module.as_deref() {
            None => (
                Kind::Repair,
                "The executable is patched, but the runtime is missing. Patch Game will repair it.",
            ),
            Some(data) if payload::matches_embedded(data) => (
                Kind::Patched,
                "Executable and runtime verified. This build is installed.",
            ),
            Some(_) => (
                Kind::Update,
                "A previous runtime is installed. Patch Game will update it.",
            ),
        }
    } else if known::LEGACY.contains(&hash.as_str()) {
        (
            Kind::Legacy,
            "A supported older controls mod is installed. Ready to upgrade.",
        )
    } else {
        return Ok(Status::blocked("This executable is unsupported or modified. Requires game 1.3.4 / Steam build 20356265."));
    };
    // Check backups even on a vanilla executable, matching install's refusal rules.
    if let Some(backup) = files::optional(&root.join(BACKUP).join("RPG_001.exe"))? {
        if digest(&backup) != known::ORIGINAL {
            return Ok(Status::blocked("The original backup failed verification. Preserve it and recover a verified original before continuing."));
        }
    }
    if let Err(error) = original_for(root, &current) {
        return Ok(Status::blocked(error.to_string()));
    }
    let game = fs::canonicalize(root.join("RPG_001.exe"))?;
    let closed = process::require_closed(&game);
    let running = closed.is_err();
    let detail = if let Err(error) = closed {
        format!("{detail} {error}.")
    } else {
        detail.into()
    };
    Ok(Status {
        kind,
        detail,
        can_patch: !running,
        can_unpatch: !running && kind != Kind::Original,
        running,
    })
}
