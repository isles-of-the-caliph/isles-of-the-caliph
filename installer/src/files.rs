use crate::{ensure, Result};
use std::{
    fs,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};

pub fn optional(path: &Path) -> Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(data) => Ok(Some(data)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", path.display()).into()),
    }
}
pub fn no_symlinks(root: &Path, relative: &str) -> Result<()> {
    let mut path = root.to_owned();
    for component in Path::new(relative).components() {
        path.push(component);
        match fs::symlink_metadata(&path) {
            Ok(meta) => ensure(
                !meta.file_type().is_symlink(),
                &format!("Refusing symlink: {}", path.display()),
            )?,
            Err(e) if e.kind() == ErrorKind::NotFound => break,
            Err(e) => return Err(e.into()),
        }
    }
    Ok(())
}
pub fn atomic(path: &Path, data: &[u8]) -> Result<()> {
    let mut file =
        tempfile::NamedTempFile::new_in(path.parent().ok_or("Missing parent directory")?)?;
    file.write_all(data)?;
    if let Ok(meta) = fs::metadata(path) {
        file.as_file().set_permissions(meta.permissions())?;
    }
    file.as_file().sync_all()?;
    // tempfile uses atomic replacement on both Windows and Unix.
    file.persist(path)
        .map_err(|e| format!("Cannot replace {}: {}", path.display(), e.error))?;
    Ok(())
}
fn apply(path: &Path, data: Option<&[u8]>) -> Result<()> {
    if let Some(data) = data {
        atomic(path, data)
    } else {
        match fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.into()),
        }
    }
}
pub struct Change {
    pub path: PathBuf,
    pub before: Option<Vec<u8>>,
    pub after: Option<Vec<u8>>,
}
pub fn transaction(changes: &[Change]) -> Result<()> {
    commit(changes, |_, change| {
        apply(&change.path, change.after.as_deref())
    })
}
fn commit(changes: &[Change], mut write: impl FnMut(usize, &Change) -> Result<()>) -> Result<()> {
    // Check the whole plan again before touching installed files.
    for change in changes {
        ensure(
            optional(&change.path)? == change.before,
            "Files changed during preparation; retry with the game closed",
        )?;
    }
    for (i, change) in changes.iter().enumerate() {
        if let Err(error) = write(i, change) {
            let mut failures = Vec::new();
            for previous in changes[..i].iter().rev() {
                if let Err(e) = apply(&previous.path, previous.before.as_deref()) {
                    failures.push(e.to_string());
                }
            }
            return Err(if failures.is_empty(){format!("{error}; previous changes rolled back")}else{format!("{error}; rollback also failed: {}. Keep isles-original-backup and retry restore.",failures.join("; "))}.into());
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failed_commit_restores_files_and_removes_new_files() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a");
        let b = dir.path().join("b");
        let c = dir.path().join("c");
        fs::write(&a, b"original").unwrap();
        let changes = vec![
            Change {
                path: a.clone(),
                before: Some(b"original".to_vec()),
                after: Some(b"new".to_vec()),
            },
            Change {
                path: b.clone(),
                before: None,
                after: Some(vec![1]),
            },
            Change {
                path: c,
                before: None,
                after: Some(vec![2]),
            },
        ];
        assert!(commit(&changes, |i, c| if i == 2 {
            Err("Injected failure".into())
        } else {
            apply(&c.path, c.after.as_deref())
        })
        .is_err());
        assert_eq!(fs::read(a).unwrap(), b"original");
        assert!(!b.exists());
    }
    #[test]
    fn stale_plan_is_rejected_without_changes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a");
        fs::write(&path, b"user edit").unwrap();
        assert!(transaction(&[Change {
            path: path.clone(),
            before: None,
            after: Some(vec![1])
        }])
        .is_err());
        assert_eq!(fs::read(path).unwrap(), b"user edit");
    }
}
