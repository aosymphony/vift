// tests: create vm, create container
//! `aoex vift create vm|container` hands the call to vvft or vcft through
//! the dispatcher as it was given: a stand-in dispatcher (AOEX_AO_BIN)
//! records what it was handed and answers with its own exit code.

use std::os::unix::fs::PermissionsExt;
use std::process::Command;

fn stand_in(dir: &std::path::Path) -> std::path::PathBuf {
    let p = dir.join("aoex");
    std::fs::write(&p, format!("#!/bin/sh\nprintf '%s\\n' \"$@\" > {}/handed\nexit 3\n", dir.display())).unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    p
}

fn vift(dir: &std::path::Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_aoex-vift")).args(args).env("AOEX_AO_BIN", stand_in(dir)).env("AO_HOME", dir).output().unwrap()
}

#[test]
fn a_new_vm_and_a_new_container_are_handed_to_their_member_as_given() {
    let d = tempfile::tempdir().unwrap();
    let o = vift(d.path(), &["create", "vm", "--target", "libvirt:///session/web", "--cpus", "2", "--cpu-priority", "high"]);
    assert_eq!(o.status.code(), Some(3), "the member's exit: {}", String::from_utf8_lossy(&o.stderr));
    let handed = std::fs::read_to_string(d.path().join("handed")).unwrap();
    assert_eq!(handed.lines().collect::<Vec<_>>(), ["vvft", "create", "vm", "--target", "libvirt:///session/web", "--cpus", "2", "--cpu-priority", "high"]);
    let o = vift(d.path(), &["create", "container", "--target=podman:///user/web", "--read-only", "on"]);
    assert_eq!(o.status.code(), Some(3));
    let handed = std::fs::read_to_string(d.path().join("handed")).unwrap();
    assert_eq!(handed.lines().collect::<Vec<_>>(), ["vcft", "create", "container", "--target=podman:///user/web", "--read-only", "on"]);
    // the wrong kind: refused before anything is handed over
    std::fs::remove_file(d.path().join("handed")).unwrap();
    let o = vift(d.path(), &["create", "vm", "--target", "podman:///user/web"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&o.stderr).contains("create container"));
    assert!(!d.path().join("handed").exists());
}
