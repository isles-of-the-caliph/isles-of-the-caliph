use isles_installer::{
    manage,
    status::{inspect, Kind},
};
use std::{env, fs, path::Path, process::Command};

#[test]
fn status_disables_patch_actions_for_missing_or_unknown_games() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let missing = inspect(root).unwrap();
    assert_eq!(missing.kind, Kind::Missing);
    assert!(!missing.can_patch && !missing.can_unpatch);
    fs::write(root.join("RPG_001.exe"), b"unknown game").unwrap();
    let blocked = inspect(root).unwrap();
    assert_eq!(blocked.kind, Kind::Blocked);
    assert!(!blocked.can_patch && !blocked.can_unpatch);
}

#[test]
#[ignore = "requires ISLES_TEST_ORIGINAL pointing to a private verified vanilla executable"]
fn status_tracks_real_installation_without_touching_the_game() {
    let original =
        fs::read(env::var_os("ISLES_TEST_ORIGINAL").expect("private fixture path")).unwrap();
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    // Use the same synthetic scenery as the Rust/Python private parity test.
    let python = env::var_os("PYTHON")
        .unwrap_or_else(|| if cfg!(windows) { "python" } else { "python3" }.into());
    let fixtures = Command::new(python)
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../tools"))
        .args(["-c", "from pathlib import Path; import sys; from test_flora import fixtures; fixtures(Path(sys.argv[1]))"])
        .arg(root)
        .status()
        .expect("run the Python 3 scenery fixture generator");
    assert!(fixtures.success());
    fs::write(root.join("RPG_001.exe"), &original).unwrap();
    let status = inspect(root).unwrap();
    assert_eq!(status.kind, Kind::Original);
    assert!(status.can_patch && !status.can_unpatch);
    manage("install", root).unwrap();
    let status = inspect(root).unwrap();
    assert_eq!(status.kind, Kind::Patched);
    assert!(status.can_patch && status.can_unpatch);
    let module = fs::read(root.join("isles.bin")).unwrap();
    fs::remove_file(root.join("isles.bin")).unwrap();
    let status = inspect(root).unwrap();
    assert_eq!(status.kind, Kind::Repair);
    assert!(status.can_patch && status.can_unpatch);
    fs::write(root.join("isles.bin"), b"changed").unwrap();
    let status = inspect(root).unwrap();
    assert_eq!(status.kind, Kind::Blocked);
    assert!(!status.can_patch && !status.can_unpatch);
    fs::write(root.join("isles.bin"), module).unwrap();
    manage("restore", root).unwrap();
    assert_eq!(inspect(root).unwrap().kind, Kind::Original);
    assert_eq!(fs::read(root.join("RPG_001.exe")).unwrap(), original);
}
