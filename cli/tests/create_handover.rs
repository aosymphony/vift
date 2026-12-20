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
    Command::new(env!("CARGO_BIN_EXE_aoex-vift")).args(args).env("AOEX_AO_BIN", stand_in(dir)).env("AO_HOME", dir).env("AO_FORMER_AS_OF", "1.1.70").output().unwrap()
}

#[test]
fn a_new_vm_and_a_new_container_are_handed_to_their_member_as_given() {
    let d = tempfile::tempdir().unwrap();
    let o = vift(d.path(), &["create", "vm", "--platform", "libvirt:///session", "--name", "web", "--cpus", "2", "--cpu-priority", "high"]);
    assert_eq!(o.status.code(), Some(3), "the member's exit: {}", String::from_utf8_lossy(&o.stderr));
    assert_eq!(String::from_utf8_lossy(&o.stderr), "", "the new form says nothing of its own");
    let handed = std::fs::read_to_string(d.path().join("handed")).unwrap();
    assert_eq!(handed.lines().collect::<Vec<_>>(), ["vvft", "create", "vm", "--vm", "libvirt:///session/web", "--cpus", "2", "--cpu-priority", "high"]);
    let o = vift(d.path(), &["create", "container", "--container=podman:///user/web", "--read-only", "on"]);
    assert_eq!(o.status.code(), Some(3));
    let handed = std::fs::read_to_string(d.path().join("handed")).unwrap();
    assert_eq!(handed.lines().collect::<Vec<_>>(), ["vcft", "create", "container", "--container", "podman:///user/web", "--read-only", "on"]);
    // the wrong kind: refused before anything is handed over
    std::fs::remove_file(d.path().join("handed")).unwrap();
    let o = vift(d.path(), &["create", "vm", "--platform", "podman:///user", "--name", "web"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&o.stderr).contains("create container"));
    // a VM without its name, a container without its place: refused, nothing handed over
    let o = vift(d.path(), &["create", "vm", "--platform", "libvirt:///session"]);
    assert!(o.status.code() == Some(2) && String::from_utf8_lossy(&o.stderr).contains("--name"), "{}", String::from_utf8_lossy(&o.stderr));
    let o = vift(d.path(), &["create", "container"]);
    assert!(o.status.code() == Some(2) && String::from_utf8_lossy(&o.stderr).contains("--container"), "{}", String::from_utf8_lossy(&o.stderr));
    assert!(!d.path().join("handed").exists());
}

#[test]
fn the_former_target_runs_with_a_warning_until_its_release() {
    let d = tempfile::tempdir().unwrap();
    // create vm --target <uri>/<name>: split into --platform and --name, said once
    let o = vift(d.path(), &["create", "vm", "--target", "libvirt:///session/web", "--cpus", "2"]); // former-form: keep
    assert_eq!(o.status.code(), Some(3), "{}", String::from_utf8_lossy(&o.stderr));
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains("warning: aoex vift create vm --target libvirt:///session/web is an old form — write aoex vift create vm --platform libvirt:///session --name web (the old one is refused from v1.1.71)"), "{err}"); // former-form: keep
    let handed = std::fs::read_to_string(d.path().join("handed")).unwrap();
    assert_eq!(handed.lines().collect::<Vec<_>>(), ["vvft", "create", "vm", "--vm", "libvirt:///session/web", "--cpus", "2"]);
    // create container --target: the same place under --container
    let o = vift(d.path(), &["create", "container", "--target=podman:///user/web"]); // former-form: keep
    assert_eq!(o.status.code(), Some(3));
    assert!(String::from_utf8_lossy(&o.stderr).contains("write aoex vift create container --container podman:///user/web"), "{}", String::from_utf8_lossy(&o.stderr));
    let handed = std::fs::read_to_string(d.path().join("handed")).unwrap();
    assert_eq!(handed.lines().collect::<Vec<_>>(), ["vcft", "create", "container", "--container", "podman:///user/web"]);
    // from its release on: refused, nothing handed over
    std::fs::remove_file(d.path().join("handed")).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_aoex-vift"))
        .args(["create", "vm", "--target", "libvirt:///session/web"]) // former-form: keep
        .env("AOEX_AO_BIN", stand_in(d.path()))
        .env("AO_HOME", d.path())
        .env("AO_FORMER_AS_OF", "1.1.71")
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&o.stderr).contains("is an old form, refused since v1.1.71 — write aoex vift create vm --platform libvirt:///session --name web"), "{}", String::from_utf8_lossy(&o.stderr));
    assert!(!d.path().join("handed").exists());
}
