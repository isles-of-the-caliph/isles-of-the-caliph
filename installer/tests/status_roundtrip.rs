use isles_installer::{
    manage,
    status::{inspect, Kind},
};
use std::{env, fs};

#[test]
#[ignore = "requires ISLES_TEST_ORIGINAL pointing to a private verified vanilla executable"]
fn status_tracks_real_installation_without_touching_the_game() {
    let original =
        fs::read(env::var_os("ISLES_TEST_ORIGINAL").expect("private fixture path")).unwrap();
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    assert_eq!(inspect(root).unwrap().kind, Kind::Missing);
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
    fs::write(root.join("RPG_001.exe"), b"unknown game").unwrap();
    assert_eq!(inspect(root).unwrap().kind, Kind::Blocked);
}
