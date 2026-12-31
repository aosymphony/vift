//! THE COMMAND OF vift END TO END (hermetic: this package's binary only,
//! AO_HOME, AO_DATA, HOME and the users file under a temporary directory):
//!
//! * `--help` lists every command of the table, and `serve`;
//! * a command not built yet is refused with its catalogued message
//!   (VIFT1001E, its phase) and exit 2 — nothing is done;
//! * the built verbs answer: info, docs, config, check, members;
//! * the hosts under management, the platforms on them and the combined
//!   inventory, against a stand-in of `aoex` (the inventory's answers from
//!   files): the register kept, the filters, the checks, the refusals;
//! * the shared verbs work: `policy` (ao-clap) and `serve` (the REST API).

use std::io::{Read, Write};
use std::process::{Command, Output, Stdio};

const FAMILY: &str = "vift";
const BIN: &str = env!("CARGO_BIN_EXE_aoex-vift");

struct Estate(tempfile::TempDir);

impl Estate {
    fn new() -> Self {
        let d = tempfile::tempdir().unwrap();
        for s in ["home", "data", "user"] {
            std::fs::create_dir_all(d.path().join(s)).unwrap();
        }
        Estate(d)
    }
    fn cmd(&self, args: &[&str]) -> Command {
        let mut c = Command::new(BIN);
        c.args(args)
            .env("AO_HOME", self.0.path().join("home"))
            .env("AO_DATA", self.0.path().join("data"))
            .env("HOME", self.0.path().join("user"))
            .env("AO_USERS_FILE", self.0.path().join("no-accounts.toml"))
            .env("PATH", "/usr/bin:/bin")
            .env_remove("AO_SESSION")
            .env_remove("AO_CFGS_CATALOGUE_ROOT");
        c
    }
    fn run(&self, args: &[&str]) -> Output {
        self.cmd(args).output().unwrap()
    }
}

fn text(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).to_string() + &String::from_utf8_lossy(&o.stderr)
}

#[test]
fn help_lists_every_command_and_serve() {
    let e = Estate::new();
    let o = e.run(&["--help"]);
    assert!(o.status.success(), "{}", text(&o));
    let t = text(&o);
    for verb in ["add", "list", "show", "update", "remove", "inventory", "capacity", "events", "search", "members", "info", "docs", "config", "check"] {
        assert!(t.lines().any(|l| l.split(|c: char| c == ',' || c.is_whitespace()).any(|w| w == verb)), "--help lacks {verb}:\n{t}");
    }
    assert!(t.contains("serve") && t.contains("policy"), "{t}");
}

#[test]
fn the_events_of_both_members_stand_in_one_stream() {
    // tests: events
    let e = Estate::new();
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("platforms.json"), r#"{"platforms":[{"uri":"podman:///user","name":"kvm1-podman","kind":"container","node":""}]}"#).unwrap();
    std::fs::write(
        dir.path().join("vvft-events.json"),
        r#"{"events":[{"at":"2026-12-12T10:00:05Z","command":"stop vm","target":"libvirt+ssh://kvm1/system/web01","outcome":"ok","detail":"","user":"ada"},{"at":"2026-12-12T10:00:01Z","command":"start vm","target":"libvirt+ssh://kvm2/system/db01","outcome":"refused","detail":"no such VM","user":"ada"}]}"#,
    )
    .unwrap();
    std::fs::write(dir.path().join("vcft-events.json"), r#"{"events":[{"at":"2026-12-12T10:00:03Z","command":"start container","target":"podman:///user/web","outcome":"ok","detail":"","user":"bob"}]}"#).unwrap();
    let all = json(&stand_in(&e, &["events", "--output", "json"], dir.path()));
    let rows = all["events"].as_array().unwrap();
    assert_eq!(rows.iter().map(|r| (r["member"].as_str().unwrap(), r["command"].as_str().unwrap())).collect::<Vec<_>>(), [("vvft", "stop vm"), ("vcft", "start container"), ("vvft", "start vm")]);
    assert_eq!(all["members"].as_array().unwrap().iter().filter(|m| m["answered"] == true).count(), 2);
    // the newest two; the events on one host: its engine's (a connection of the host) and the URIs that name it
    assert_eq!(json(&stand_in(&e, &["events", "--limit", "2", "--output", "json"], dir.path()))["events"].as_array().unwrap().len(), 2);
    assert!(stand_in(&e, &["add", "host", "--name", "kvm1", "--connection", "kvm1-podman"], dir.path()).status.success());
    let kvm1 = json(&stand_in(&e, &["events", "--host", "host:kvm1", "--output", "json"], dir.path()));
    assert_eq!(kvm1["events"].as_array().unwrap().iter().map(|r| r["command"].as_str().unwrap()).collect::<Vec<_>>(), ["stop vm", "start container"]);
    // for a person: one line per event, its member named
    let t = text(&stand_in(&e, &["events"], dir.path()));
    assert!(t.contains("2026-12-12T10:00:01Z  vvft  refused     start vm  libvirt+ssh://kvm2/system/db01  — no such VM"), "{t}");
    // one member does not answer: named, the other's events shown; none answers: a failure
    std::fs::remove_file(dir.path().join("vcft-events.json")).unwrap();
    let o = stand_in(&e, &["events", "--output", "json"], dir.path());
    assert!(o.status.success() && String::from_utf8_lossy(&o.stderr).contains("vcft does not answer"), "{}", text(&o));
    let one = json(&o);
    assert_eq!(one["events"].as_array().unwrap().len(), 2);
    assert_eq!(one["members"][1]["answered"], false);
    std::fs::remove_file(dir.path().join("vvft-events.json")).unwrap();
    let o = stand_in(&e, &["events"], dir.path());
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
    assert!(text(&o).contains("no member answers"), "{}", text(&o));
    // refused before anything is asked
    for (argv, why) in [(vec!["events", "--limit", "0"], "a count from 1"), (vec!["events", "--duration", "5s"], "give --follow true with it"), (vec!["events", "--follow", "true", "--duration", "soon"], "a time like 30s")] {
        let o = stand_in(&e, &argv, dir.path());
        assert_eq!(o.status.code(), Some(1), "{argv:?}: {}", text(&o));
        assert!(text(&o).contains(why), "{argv:?}: {}", text(&o));
    }
}

// tests: events
#[test]
fn the_events_correlated_are_one_per_cause_with_one_notice() {
    let e = Estate::new();
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("platforms.json"), r#"{"platforms":[{"uri":"libvirt+ssh://kvm1/system","name":"kvm1-libvirt","kind":"vm","node":""},{"uri":"podman:///user","name":"kvm1-podman","kind":"container","node":""}]}"#).unwrap();
    // vvft: a start refused three times, the host kvm1 not recovered and a VM on it stopped unexpectedly; vcft: a container on kvm1 failed, one started
    std::fs::write(
        dir.path().join("vvft-events.json"),
        r#"{"events":[{"at":"2026-12-12T10:06:00Z","command":"watch events","target":"libvirt+ssh://kvm1/system/web01","outcome":"unexpected","detail":"lifecycle: Stopped Failed","user":"aoadm","source":"platform"},{"at":"2026-12-12T10:05:00Z","command":"recover host","target":"host:kvm1","outcome":"failed","detail":"not fenced: the BMC does not answer","user":"aoadm"},{"at":"2026-12-12T10:04:00Z","command":"start vm","target":"libvirt+ssh://kvm2/system/db01","outcome":"refused","detail":"no such VM","user":"ada"},{"at":"2026-12-12T10:02:00Z","command":"start vm","target":"libvirt+ssh://kvm2/system/db01","outcome":"refused","detail":"no such VM","user":"ada"},{"at":"2026-12-12T10:00:00Z","command":"start vm","target":"libvirt+ssh://kvm2/system/db01","outcome":"refused","detail":"no such VM","user":"ada"}]}"#,
    )
    .unwrap();
    std::fs::write(dir.path().join("vcft-events.json"), r#"{"events":[{"at":"2026-12-12T10:07:00Z","command":"start container","target":"podman:///user/web","outcome":"failed","detail":"the engine does not answer","user":"bob"},{"at":"2026-12-12T10:01:00Z","command":"start container","target":"podman:///user/cache","outcome":"ok","detail":"","user":"bob"}]}"#).unwrap();
    assert!(stand_in(&e, &["add", "host", "--name", "kvm1", "--connection", "kvm1-podman"], dir.path()).status.success());
    // a stand-in of the notifier: every notice a line of its file
    let told = dir.path().join("told");
    let ntfr = dir.path().join("ntfr.sh");
    std::fs::write(&ntfr, format!("#!/bin/sh\necho \"$*\" >> {}\necho '{{\"delivered\":[]}}'\n", told.display())).unwrap();
    std::fs::set_permissions(&ntfr, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let run = |args: &[&str]| e.cmd(args).env("AO_VIFT_AOEX", concat!(env!("CARGO_MANIFEST_DIR"), "/../specs/test/cli/fixtures/stand-in-aoex.sh")).env("STAND_IN", dir.path()).env("AO_NOTIFY_BIN", &ntfr).output().unwrap();
    // seven events, three correlated events: the refusal ×3 (EC1), the host's failure with its three members across both members (EC2, EC3), the start that no rule takes
    let o = run(&["events", "--correlate", "true", "--output", "json"]);
    assert!(o.status.success(), "{}", text(&o));
    let v = json(&o);
    let all = v["correlated"].as_array().unwrap();
    assert_eq!((v["events"].as_u64(), all.len(), v["folded"].as_u64(), v["rules"].as_str()), (Some(7), 3, Some(2), Some("shipped")), "{v}");
    let refused = all.iter().find(|c| c["rule"] == "refused").unwrap();
    assert_eq!((refused["count"].as_u64(), refused["first_seen"].as_str(), refused["last_seen"].as_str()), (Some(3), Some("2026-12-12T10:00:00Z"), Some("2026-12-12T10:04:00Z")));
    let failure = all.iter().find(|c| c["rule"] == "failure").unwrap();
    assert_eq!(failure["count"], 3);
    assert_eq!(failure["root"], "host:kvm1", "the host that failed is the root of what failed on its platform and its engine: {failure}");
    assert_eq!(failure["symptoms"], serde_json::json!(["libvirt+ssh://kvm1/system/web01", "podman:///user/web"]));
    let members: Vec<&str> = failure["events"].as_array().unwrap().iter().map(|r| r["member"].as_str().unwrap()).collect();
    assert_eq!(members, ["vvft", "vvft", "vcft"], "the members' events with it, of both members");
    assert!(told.metadata().is_err(), "nobody is told without --notify true");
    // for a person, and one correlated event with every event in it (EC6)
    let t = text(&run(&["events", "--correlate", "true"]));
    assert!(t.contains("×3") && t.contains("7 event(s) in 3 correlated event(s), 2 of them of more than one event — rules: shipped"), "{t}");
    let id = refused["id"].as_str().unwrap();
    let t = text(&run(&["events", "--correlate", "true", "--id", id]));
    assert_eq!(t.lines().filter(|l| l.starts_with("    2026-12-12T10:0") && l.contains("start vm")).count(), 3, "{t}");
    let o = run(&["events", "--correlate", "true", "--id", "no-such-id"]);
    assert!(o.status.code() == Some(1) && text(&o).contains("no correlated event of this id"), "{}", text(&o));
    // one notice per correlated event a rule made — two, not seven (EC5)
    let o = run(&["events", "--correlate", "true", "--notify", "true", "--output", "json"]);
    assert_eq!(json(&o)["notified"], 2, "{}", text(&o));
    let lines = std::fs::read_to_string(&told).unwrap();
    assert_eq!(lines.lines().count(), 2, "{lines}");
    assert!(lines.lines().all(|l| l.starts_with("send ") && l.contains("vift.events.correlated") && l.contains("vift.events:")), "{lines}");
    // a rule of one's own and a window for every rule
    let rules = dir.path().join("rules.yaml");
    std::fs::write(&rules, "rules:\n  - name: by-member\n    key: [member]\n    window: 1h\n").unwrap();
    let v = json(&run(&["events", "--correlate", "true", "--rules", rules.to_str().unwrap(), "--output", "json"]));
    assert_eq!(v["correlated"].as_array().unwrap().iter().map(|c| (c["key"]["member"].as_str().unwrap(), c["count"].as_u64().unwrap())).collect::<Vec<_>>(), [("vcft", 2), ("vvft", 5)], "{v}");
    let v = json(&run(&["events", "--correlate", "true", "--window", "30s", "--output", "json"]));
    assert_eq!(v["folded"], 0, "30 seconds: the refusals two minutes apart are three, the failures a minute apart each their own: {v}");
    // the standing form (EC4): what is there opens, then the stream ends with its time
    let o = run(&["events", "--correlate", "true", "--follow", "true", "--duration", "1s"]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(String::from_utf8_lossy(&o.stdout).lines().filter(|l| l.starts_with("opened ") || l.starts_with("updated") || l.starts_with("closed ")).count() >= 2, "{}", text(&o));
    // refused before anything is asked
    for (argv, why) in [(vec!["events", "--notify", "true"], "give --correlate true with them"), (vec!["events", "--correlate", "true", "--window", "soon"], "--window soon"), (vec!["events", "--correlate", "true", "--rules", "/nowhere/rules.yaml"], "the rules /nowhere/rules.yaml")] {
        let o = run(&argv);
        assert_eq!(o.status.code(), Some(1), "{argv:?}: {}", text(&o));
        assert!(text(&o).contains(why), "{argv:?}: {}", text(&o));
    }
}

// tests: watch events
#[test]
fn watch_events_follows_every_platform_and_names_what_is_not_followed() {
    let e = Estate::new();
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("platforms.json"), r#"{"platforms":[{"uri":"libvirt+ssh://kvm1/system","name":"kvm1-libvirt","kind":"vm","node":""},{"uri":"podman+ssh://kvm1/user","name":"kvm1-podman","kind":"container","node":""},{"uri":"pve://pve1:8006","name":"pve1","kind":"vm","node":""}]}"#).unwrap();
    // two are followed to their end, the one its member does not follow is named with the member's reason
    let o = stand_in(&e, &["watch", "events", "--duration", "1s", "--output", "json"], dir.path());
    assert!(o.status.success(), "{}", text(&o));
    let v = json(&o);
    assert_eq!((v["followed"].as_u64(), v["not_followed"].as_u64()), (Some(2), Some(1)), "{v}");
    assert_eq!(v["watchers"][2]["followed"], false);
    assert!(v["watchers"][2]["why"].as_str().unwrap().contains("only a libvirt platform is followed"), "{v}");
    let calls = std::fs::read_to_string(dir.path().join("calls")).unwrap();
    for c in ["vvft watch events --platform libvirt+ssh://kvm1/system --duration 1s", "vcft watch events --engine podman+ssh://kvm1/user --duration 1s", "vvft watch events --platform pve://pve1:8006 --duration 1s"] {
        assert!(calls.lines().any(|l| l == c), "{c}: {calls}");
    }
    let t = text(&stand_in(&e, &["watch", "events", "--host", "host:pve1"], dir.path()));
    assert!(t.contains("not followed  pve://pve1:8006  (vvft) — VVFT1042E") && t.contains("0 of 1 platform(s) and engine(s) followed"), "{t}");
    assert_eq!(stand_in(&e, &["watch", "events", "--host", "host:pve1"], dir.path()).status.code(), Some(1), "nothing followed is a failure");
    // refused: a host without a platform, a duration that is no time
    let o = stand_in(&e, &["watch", "events", "--host", "host:nowhere"], dir.path());
    assert!(o.status.code() == Some(1) && text(&o).contains("no platform or engine on this host"), "{}", text(&o));
    let o = stand_in(&e, &["watch", "events", "--duration", "soon"], dir.path());
    assert!(o.status.code() == Some(1) && text(&o).contains("a time like 30s"), "{}", text(&o));
}

// tests: add host, update host, remove host, list hosts, show host
#[test]
fn the_hosts_are_one_register_for_every_node_of_the_estate() {
    let (n1, n2) = (Estate::new(), Estate::new());
    let shared = tempfile::tempdir().unwrap();
    let on = |e: &Estate, args: &[&str]| e.cmd(args).env("AO_ESTATE_STORE", shared.path()).env("AO_VIFT_AOEX", "/bin/false").output().unwrap();
    let names = |e: &Estate| json(&on(e, &["list", "hosts", "--output", "json"]))["hosts"].as_array().unwrap().iter().map(|h| h["name"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    // the second node kept a register of its own before
    assert!(n2.run(&["add", "host", "--name", "kvm9", "--address", "kvm9.example"]).status.success());
    assert!(n2.run(&["add", "host", "--name", "kvm1", "--address", "old.example"]).status.success());
    let o = on(&n1, &["add", "host", "--name", "kvm1", "--address", "kvm1.example"]);
    assert!(o.status.success(), "{}", text(&o));
    // what one node registers every node sees; what a node kept for itself is not lost, the estate's wins
    assert_eq!(names(&n2), ["kvm1", "kvm9"]);
    assert!(json(&on(&n2, &["show", "host", "--name", "kvm1", "--output", "json"])).to_string().contains("kvm1.example"));
    assert_eq!(names(&n1), ["kvm1"], "not taken over yet");
    // its first change takes it over
    assert!(on(&n2, &["update", "host", "--name", "kvm9", "--label", "env=test"]).status.success());
    assert_eq!(names(&n1), ["kvm1", "kvm9"]);
    let own = n2.0.path().join("data/vift");
    assert!(!own.join("hosts.json").exists() && own.join("hosts.json.taken-over").exists());
    // a host taken out of it does not come back from the node's old file
    assert!(on(&n2, &["remove", "host", "--name", "kvm9", "--force", "true"]).status.success());
    assert_eq!((names(&n1), names(&n2)), (vec!["kvm1".to_string()], vec!["kvm1".to_string()]));
    // a store that is not mounted is said, no register is started
    let o = n1.cmd(&["add", "host", "--name", "kvm3", "--address", "x"]).env("AO_ESTATE_STORE", shared.path().join("away")).output().unwrap();
    assert!(!o.status.success() && text(&o).contains("is not there"), "{}", text(&o));
    assert!(!n1.0.path().join("data/vift/hosts.json").exists());
}

// tests: watch events
#[test]
fn stress_forty_platforms_are_followed_in_parallel_and_each_ends() {
    let e = Estate::new();
    let dir = tempfile::tempdir().unwrap();
    let rows: Vec<String> = (0..40).map(|i| if i % 2 == 0 { format!(r#"{{"uri":"libvirt+ssh://kvm{i}/system","name":"kvm{i}","kind":"vm","node":""}}"#) } else { format!(r#"{{"uri":"podman+ssh://kvm{i}/user","name":"kvm{i}-podman","kind":"container","node":""}}"#) }).collect();
    std::fs::write(dir.path().join("platforms.json"), format!(r#"{{"platforms":[{}]}}"#, rows.join(","))).unwrap();
    let o = stand_in(&e, &["watch", "events", "--duration", "1s", "--output", "json"], dir.path());
    let v = json(&o);
    assert_eq!((v["followed"].as_u64(), v["not_followed"].as_u64()), (Some(40), Some(0)), "{v}");
    assert!(v["watchers"].as_array().unwrap().iter().all(|w| w["ended"].as_str().is_some_and(|s| s.starts_with("followed for"))), "{v}");
}

// tests: events
#[test]
fn what_a_platform_said_is_marked_and_filtered_by_its_source() {
    let e = Estate::new();
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("platforms.json"), r#"{"platforms":[]}"#).unwrap();
    std::fs::write(dir.path().join("vvft-events.json"), r#"{"events":[{"at":"2026-12-12T10:00:05Z","command":"watch events","target":"libvirt+ssh://kvm1/system/web01","outcome":"unexpected","detail":"lifecycle: Stopped Failed","user":"aoadm","source":"platform"},{"at":"2026-12-12T10:00:01Z","command":"start vm","target":"libvirt+ssh://kvm1/system/web01","outcome":"ok","detail":"","user":"ada"}]}"#).unwrap();
    std::fs::write(dir.path().join("vcft-events.json"), r#"{"events":[{"at":"2026-12-12T10:00:03Z","command":"watch events","target":"podman:///user/web","outcome":"event","detail":"died","user":"aoadm","source":"platform"}]}"#).unwrap();
    let v = json(&stand_in(&e, &["events", "--output", "json"], dir.path()));
    assert_eq!(v["events"].as_array().unwrap().iter().map(|r| r["source"].as_str().unwrap()).collect::<Vec<_>>(), ["platform", "platform", "member"]);
    let v = json(&stand_in(&e, &["events", "--source", "platform", "--output", "json"], dir.path()));
    assert_eq!(v["events"].as_array().unwrap().iter().map(|r| r["member"].as_str().unwrap()).collect::<Vec<_>>(), ["vvft", "vcft"]);
    let v = json(&stand_in(&e, &["events", "--source", "member", "--output", "json"], dir.path()));
    assert_eq!(v["events"].as_array().unwrap().len(), 1);
    assert_eq!(v["events"][0]["command"], "start vm");
    let t = text(&stand_in(&e, &["events"], dir.path()));
    assert!(t.contains("2026-12-12T10:00:05Z  vvft  unexpected  watch events  libvirt+ssh://kvm1/system/web01  ← platform  — lifecycle: Stopped Failed"), "{t}");
    assert!(t.contains("2026-12-12T10:00:01Z  vvft  ok          start vm  libvirt+ssh://kvm1/system/web01\n") || t.trim_end().ends_with("start vm  libvirt+ssh://kvm1/system/web01"), "{t}");
    let o = stand_in(&e, &["events", "--source", "elsewhere"], dir.path());
    assert!(o.status.code() == Some(1) && text(&o).contains("--source elsewhere"), "{}", text(&o));
}

// tests: onboard host
#[test]
fn onboard_host_runs_the_six_steps_and_stops_at_the_one_that_fails() {
    let e = Estate::new();
    let dir = tempfile::tempdir().unwrap();
    // something that answers at the host's address
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("127.0.0.1:{}", listener.local_addr().unwrap().port());
    std::fs::write(dir.path().join("platforms.json"), r#"{"platforms":[{"uri":"podman://kvm1","name":"kvm1-engine","kind":"container","connected":true,"node":""}]}"#).unwrap();
    let call = ["onboard", "host", "--name", "kvm1", "--address", &address, "--label", "env=test", "--platform", "libvirt+ssh://kvm1/system", "--engine", "podman://kvm1", "--output", "json"];
    // a dry run says every step and its commands, and changes nothing
    let dry: Vec<&str> = call.iter().copied().chain(["--dry-run", "true"]).collect();
    let o = stand_in(&e, &dry, dir.path());
    assert!(o.status.success(), "{}", text(&o));
    let v = json(&o);
    assert_eq!(v["steps"].as_array().unwrap().iter().map(|s| (s["step"].as_str().unwrap(), s["outcome"].as_str().unwrap())).collect::<Vec<_>>(), [("register", "would"), ("check", "would"), ("discover", "would"), ("ingest", "would"), ("probe", "would"), ("monitor", "would")]);
    assert_eq!(v["steps"][3]["calls"][0], "aoex vvft add platform --platform libvirt+ssh://kvm1/system --name kvm1-libvirt --label env=test");
    assert!(dir.path().join("calls").metadata().is_err(), "a dry run calls nobody");
    assert!(text(&stand_in(&e, &["list", "hosts"], dir.path())).contains("no host"), "and registers nothing");
    // a step that fails ends the run: the discovery is refused, the rest is not run, the host stays registered
    std::fs::write(dir.path().join("discover-fails"), "").unwrap();
    let o = stand_in(&e, &call, dir.path());
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
    let v = json(&o);
    assert_eq!(v["steps"].as_array().unwrap().iter().map(|s| s["outcome"].as_str().unwrap()).collect::<Vec<_>>(), ["ok", "ok", "failed", "not run", "not run", "not run"], "{v}");
    assert!(v["steps"][2]["detail"].as_str().unwrap().contains("the host does not take the key"));
    // the same call again: the host is passed over, the platform is registered, the engine the inventory lists keeps its name, both are bound and probed, monitoring is told
    std::fs::remove_file(dir.path().join("discover-fails")).unwrap();
    std::fs::remove_file(dir.path().join("calls")).unwrap();
    let o = stand_in(&e, &call, dir.path());
    assert!(o.status.success(), "{}", text(&o));
    let v = json(&o);
    assert_eq!(v["ok"], true);
    assert_eq!(v["steps"].as_array().unwrap().iter().map(|s| s["outcome"].as_str().unwrap()).collect::<Vec<_>>(), ["ok"; 6], "{v}");
    assert!(v["steps"][0]["detail"].as_str().unwrap().contains("under management already"));
    assert!(v["steps"][3]["detail"].as_str().unwrap().contains("podman://kvm1 is in the inventory already (kvm1-engine)"), "{v}");
    let calls = std::fs::read_to_string(dir.path().join("calls")).unwrap();
    for c in ["disc discover connections ssh --host 127.0.0.1 --apply true --output json", "vvft add platform --platform libvirt+ssh://kvm1/system --name kvm1-libvirt --label env=test", "vvft probe platform --platform libvirt+ssh://kvm1/system --output json", "vcft probe engine --engine podman://kvm1 --output json"] {
        assert!(calls.lines().any(|l| l == c), "{c}: {calls}");
    }
    assert!(calls.lines().any(|l| l.starts_with("disc export moni --output-file ") && l.ends_with("/moni/assets.json")), "{calls}");
    assert!(!calls.contains("vcft add engine"), "an engine of the inventory is not registered again: {calls}");
    let shown = json(&stand_in(&e, &["show", "host", "--name", "kvm1", "--output", "json"], dir.path()));
    assert_eq!(shown["connections"], serde_json::json!(["kvm1-libvirt", "kvm1-engine"]), "{shown}");
    // a platform that does not run fails the probe; monitoring is not told
    std::fs::write(dir.path().join("vm-platform-state"), "stopped").unwrap();
    let o = stand_in(&e, &["onboard", "host", "--name", "kvm1", "--platform", "libvirt+ssh://kvm1/system", "--steps", "probe,monitor", "--output", "json"], dir.path());
    assert_eq!(o.status.code(), Some(1));
    let v = json(&o);
    assert_eq!(v["steps"].as_array().unwrap().iter().map(|s| s["outcome"].as_str().unwrap()).collect::<Vec<_>>(), ["skipped", "skipped", "skipped", "skipped", "failed", "not run"], "{v}");
    assert!(v["steps"][4]["detail"].as_str().unwrap().contains("libvirt+ssh://kvm1/system: stopped"));
    // for a person; refused before anything is done
    let t = text(&stand_in(&e, &["onboard", "host", "--name", "kvm2", "--dry-run", "true"], dir.path()));
    assert!(t.contains("DRY RUN — host:kvm2 would be taken under management") && t.contains("discover  skipped  host:kvm2 has no address to discover over") && t.contains("ingest    skipped  no --platform and no --engine named"), "{t}");
    for (argv, why) in [(vec!["onboard", "host", "--name", "kvm3", "--steps", "fly"], "--steps fly"), (vec!["onboard", "host", "--name", "kvm3", "--platform", "kvm3"], "an endpoint URI")] {
        let o = stand_in(&e, &argv, dir.path());
        assert!(o.status.code() == Some(1) && text(&o).contains(why), "{argv:?}: {}", text(&o));
    }
    assert!(!text(&stand_in(&e, &["list", "hosts"], dir.path())).contains("kvm3"));
}

// tests: apply workloads
#[test]
fn apply_workloads_asks_first_then_changes_what_differs() {
    let e = Estate::new();
    let dir = tempfile::tempdir().unwrap();
    let w = |n: &str, s: &str| std::fs::write(dir.path().join(n), s).unwrap();
    w("vms.json", r#"{"vms":[{"uri":"libvirt://kvm1/system/web01","state":"shut off","cpus":2,"memory_mib":2048,"labels":{}}]}"#);
    w("state.yaml", "workloads:\n- {vm: 'libvirt://kvm1/system/web01', cpus: 4, state: running}\n- {vm: 'libvirt://kvm1/system/new01', image: x}\n");
    let file = dir.path().join("state.yaml").display().to_string();
    let call = ["apply", "workloads", "--file", &file, "--output", "json"];
    // one call a member refuses: nothing is changed, whatever came before it
    w("refuse-calls", "new01|above its quota\n");
    let o = stand_in(&e, &call, dir.path());
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
    assert!(json(&o)["refused"][0].as_str().unwrap().contains("above its quota"), "{}", text(&o));
    let calls = || std::fs::read_to_string(dir.path().join("calls")).unwrap();
    assert!(calls().lines().filter(|l| !l.contains(" list ")).all(|l| l.ends_with("--dry-run true")), "{}", calls());
    assert!(!calls().contains("vcft"), "no container in the file: vcft is not asked");
    w("refuse-calls", "");
    let o = stand_in(&e, &call, dir.path());
    assert!(o.status.success(), "{}", text(&o));
    let made: Vec<String> = calls().lines().filter(|l| !l.contains(" list ") && !l.contains("--dry-run")).map(str::to_string).collect();
    assert_eq!(made, ["vvft update vm --vm libvirt://kvm1/system/web01 --cpus 4", "vvft start vm --vm libvirt://kvm1/system/web01", "vvft create vm --vm libvirt://kvm1/system/new01 --image x"]);
}

/// A list without the CPUs, and a member that does not show the workload.
// tests: apply workloads
#[test]
fn a_workload_that_is_not_shown_is_not_as_it_should_be() {
    let e = Estate::new();
    let dir = tempfile::tempdir().unwrap();
    let w = |n: &str, s: &str| std::fs::write(dir.path().join(n), s).unwrap();
    w("vms.json", r#"{"vms":[{"uri":"libvirt://kvm1/system/web01","state":"running","labels":{}}]}"#);
    w("state.yaml", "workloads:\n- {vm: 'libvirt://kvm1/system/web01', cpus: 4, state: running}\n");
    w("refuse-calls", "show vm|the platform gave no answer\n");
    let file = dir.path().join("state.yaml").display().to_string();
    let o = stand_in(&e, &["apply", "workloads", "--file", &file, "--output", "json"], dir.path());
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
    assert!(text(&o).contains("are not known") && !text(&o).contains("as they should be"), "{}", text(&o));
}

/// A disk of another size and a card of another network: said, never changed.
// tests: apply workloads
#[test]
fn a_part_that_differs_is_said_and_left_alone() {
    let e = Estate::new();
    let dir = tempfile::tempdir().unwrap();
    let w = |n: &str, s: &str| std::fs::write(dir.path().join(n), s).unwrap();
    w("vms.json", r#"{"vms":[{"uri":"libvirt://kvm1/system/web01","state":"running","cpus":4,"labels":{}}]}"#);
    w("shown.json", r#"{"disks":[{"target":"vda","device":"disk","bus":"virtio","pool":"vms","volume":"a","settings":""}],"nics":[{"type":"network","source":"dmz","mac":"m1","model":"virtio","settings":""}]}"#);
    w("state.yaml", "workloads:\n- {vm: 'libvirt://kvm1/system/web01', cpus: 4, disk: 'vms:20GiB', nic: lan, state: running}\n");
    let file = dir.path().join("state.yaml").display().to_string();
    let o = stand_in(&e, &["apply", "workloads", "--file", &file, "--output", "json"], dir.path());
    assert!(o.status.success(), "{}", text(&o));
    let v = json(&o);
    assert_eq!((v["same"].as_u64(), v["changes"].as_array().unwrap().len()), (Some(0), 0), "{v}");
    assert_eq!(v["differs"][0]["parts"], serde_json::json!(["disk 1 (vda): size: 10GiB → 20GiB", "network card 1 (m1): network: dmz → lan"]), "{v}");
    let calls = std::fs::read_to_string(dir.path().join("calls")).unwrap();
    assert!(calls.lines().all(|l| l.contains(" list ") || l.contains(" show ")), "{calls}");
    // with nothing to say it is as it should be
    w("state.yaml", "workloads:\n- {vm: 'libvirt://kvm1/system/web01', cpus: 4, disk: 'vms:10GiB', nic: dmz, state: running}\n");
    let v = json(&stand_in(&e, &["apply", "workloads", "--file", &file, "--output", "json"], dir.path()));
    assert!(v["same"] == 1 && v["differs"].as_array().unwrap().is_empty() && v["not_compared"].as_array().unwrap().is_empty(), "{v}");
}

#[test]
fn info_lists_every_command_with_its_phase() {
    let e = Estate::new();
    let o = e.run(&["info", "--output", "json"]);
    assert!(o.status.success(), "{}", text(&o));
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(v["family"], FAMILY);
    let cmds = v["commands"].as_array().unwrap();
    assert!(cmds.iter().all(|c| c["built"] == true), "every command of the table is built: {v}");
    assert!(cmds.iter().any(|c| c["command"] == "events"), "{v}");
    assert!(cmds.iter().all(|c| c["phase"].as_str().is_some_and(|p| p.starts_with('P'))), "{v}");
}

#[test]
fn check_config_and_docs_answer() {
    let e = Estate::new();
    let o = e.run(&["check", "--output", "json"]);
    assert!(o.status.success(), "{}", text(&o));
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(v["ok"], true, "{v}");
    let o = e.run(&["config", "--output", "json"]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(String::from_utf8_lossy(&o.stdout).contains("vift.runs.wl-launch"));
    let o = e.run(&["docs", "--output", "json"]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(String::from_utf8_lossy(&o.stdout).contains("\"architecture\""), "{}", text(&o));
    let o = e.run(&["docs", "--name", "no-such-document"]);
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
    assert!(text(&o).contains("VIFT1004E"), "{}", text(&o));
}

#[test]
fn policy_is_the_fleets() {
    let e = Estate::new();
    let o = e.run(&["policy", "--help"]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(text(&o).contains("set") && text(&o).contains("get"), "{}", text(&o));
}

#[test]
fn members_lists_vvft_and_vcft() {
    let e = Estate::new();
    let o = e.run(&["members", "--output", "json"]);
    assert!(o.status.success(), "{}", text(&o));
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    let names: Vec<&str> = v["members"].as_array().unwrap().iter().map(|m| m["family"].as_str().unwrap()).collect();
    assert_eq!(names, ["vvft", "vcft"]);
    // the scratch estate installs nothing: a member shown installed is a binary the fleet's lookup found
    // (fndn_prim::place::family_bin: the plugin dir, beside this binary in a shared target, the PATH)
    for m in v["members"].as_array().unwrap() {
        if m["installed"] == true {
            assert!(std::path::Path::new(m["where"].as_str().unwrap()).exists(), "{v}");
        }
    }
    assert!(text(&o).contains("VIFT1010I"), "{}", text(&o));
}

fn get(port: u16, path: &str) -> String {
    let mut body = String::new();
    for _ in 0..100 {
        if let Ok(mut s) = std::net::TcpStream::connect(("127.0.0.1", port)) {
            write!(s, "GET {path} HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n").unwrap();
            s.read_to_string(&mut body).unwrap();
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    body
}

#[test]
fn serve_is_the_familys_rest_api() {
    let e = Estate::new();
    let o = e.run(&["serve", "--help"]);
    assert!(text(&o).contains(&format!("the REST API of {FAMILY}")), "{}", text(&o));
    let mut child = e
        .cmd(&["serve", "--listen", "127.0.0.1:0"])
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let port = served_port(&mut child);
    let health = get(port, &format!("/api/v1/{FAMILY}/health"));
    let list = get(port, &format!("/api/v1/{FAMILY}"));
    let _ = Command::new("kill").arg(child.id().to_string()).status();
    let _ = child.wait();
    assert!(health.starts_with("HTTP/1.1 200") && health.contains("\"ok\":true"), "{health}");
    assert!(list.starts_with("HTTP/1.1 200") && list.contains("\"name\":"), "{list}");
}

/// THE PORT THE SERVER SAYS IT LISTENS ON. The test asks for port 0: the OS
/// chooses the port at the server's own bind, and the server holds it from
/// then on. A port the test chose itself — a listener bound and dropped —
/// is free for anyone until the server binds it: on a busy host a neighbour
/// takes it in between, and the test talks to a stranger (or the server
/// cannot bind). The rest of the server's stderr is read away on a thread,
/// so the server never waits on a full pipe.
fn served_port(child: &mut std::process::Child) -> u16 {
    use std::io::BufRead;
    let mut err = std::io::BufReader::new(child.stderr.take().expect("the server's stderr is piped"));
    let mut said = String::new();
    loop {
        let mut line = String::new();
        if err.read_line(&mut line).unwrap_or(0) == 0 {
            panic!("the server ended without saying where it listens:\n{said}");
        }
        if let Some(at) = line.find("listens on http://127.0.0.1:") {
            let digits: String = line[at + "listens on http://127.0.0.1:".len()..].chars().take_while(|c| c.is_ascii_digit()).collect();
            std::thread::spawn(move || {
                let _ = std::io::copy(&mut err, &mut std::io::sink());
            });
            return digits.parse().expect("a port");
        }
        said.push_str(&line);
    }
}

// tests: search
#[test]
fn search_asks_the_inventory() {
    let e = Estate::new();
    let asked = |args: &[&str]| text(&e.cmd(args).env("AOEX_AO_BIN", "/bin/echo").output().unwrap());
    assert!(asked(&["search", "--text", "web ao02"]).contains("estm list workloads --text web ao02"));
    let gone = e.cmd(&["search", "--text", "web"]).env("AOEX_AO_BIN", "/nowhere/aoex").output().unwrap();
    assert!(gone.status.code() == Some(1) && text(&gone).contains("VIFT1011E"), "{}", text(&gone));
}

// tests: capacity
#[test]
fn capacity_lists_the_own_nodes_and_the_hosts_reached_only_over_an_api() {
    let e = Estate::new();
    let d = e.0.path().join("stand-in");
    std::fs::create_dir_all(&d).unwrap();
    // the inventory's answer: an own node (measured) and a Proxmox VE host its manager names (not measured)
    std::fs::write(
        d.join("capacity.json"),
        r#"{"nodes":[{"node":"ao01","cpus":8,"cpus_vms":2,"load":1.0,"cpus_free":7,"memory":8589934592,"memory_vms":1073741824,"memory_free":4294967296,"vms":1,"containers":3,"storage":[{"name":"default","kind":"vm","size":107374182400,"free":53687091200}],"where":"node","measured":true,"stale":false},{"node":"pve9","host":"proxmox://pve-mgr.example:8006/pve9","platform":"proxmox://pve-mgr.example:8006","cluster":"","cpus":32,"cpus_vms":12,"load":null,"cpus_free":20,"memory":137438953472,"memory_vms":34359738368,"memory_free":103079215104,"vms":6,"containers":0,"storage":[],"maintenance":false,"where":"platform","measured":false,"source":"collect:ao01","seen":"2026-12-24T10:00:00Z","stale":false}],"not_collected":[],"interval_s":300}"#,
    )
    .unwrap();
    let all = json(&stand_in(&e, &["capacity", "--output", "json"], &d));
    assert_eq!(all["nodes"].as_array().unwrap().iter().map(|r| (r["node"].as_str().unwrap(), r["measured"].as_bool().unwrap())).collect::<Vec<_>>(), [("ao01", true), ("pve9", false)]);
    assert_eq!((all["over_api"].as_u64(), all["interval_s"].as_u64()), (Some(1), Some(300)), "the inventory's own fields are kept: {all}");
    // for a person: the host over the API is marked, its platform named, and the mark explained
    let t = text(&stand_in(&e, &["capacity"], &d));
    assert!(t.lines().any(|l| l.starts_with("host:ao01 ") && l.contains("node") && l.contains("8.0 GiB") && l.contains("default 50.0 GiB of 100.0 GiB")), "{t}");
    assert!(t.lines().any(|l| l.starts_with("host:pve9 *") && l.contains("proxmox://pve-mgr.example:8006") && l.contains("128.0 GiB")), "{t}");
    assert!(t.contains("* reached only over its platform's API") && t.contains("nothing is measured there"), "{t}");
    // one host: an own node by its name, the host over the API by its name and by the address it is registered with
    let one = |host: &str| json(&stand_in(&e, &["capacity", "--host", host, "--output", "json"], &d))["nodes"].as_array().unwrap().iter().map(|r| r["node"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    assert_eq!(one("host:ao01"), ["ao01"]);
    assert_eq!(one("pve9"), ["pve9"]);
    assert!(stand_in(&e, &["add", "host", "--name", "rack7-u3", "--address", "root@pve9:22"], &d).status.success());
    assert_eq!(one("host:rack7-u3"), ["pve9"]);
    let own = text(&stand_in(&e, &["capacity", "--host", "ao01"], &d));
    assert!(!own.contains("reached only over"), "no host over an API in it, no mark explained: {own}");
    // a host the inventory has no capacity of: said with what brings it in, and no failure
    let o = stand_in(&e, &["capacity", "--host", "host:nowhere"], &d);
    assert!(o.status.success() && text(&o).contains("no capacity of host:nowhere") && text(&o).contains("estm.collect.hypervisors"), "{}", text(&o));
    // the inventory asked once, as JSON, and never changed
    let calls = std::fs::read_to_string(d.join("calls")).unwrap();
    assert!(calls.lines().all(|l| l == "estm list capacity --output json"), "{calls}");
    // the inventory does not answer: a failure that says so
    std::fs::remove_file(d.join("capacity.json")).unwrap();
    let o = stand_in(&e, &["capacity"], &d);
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
    assert!(text(&o).contains("the inventory does not answer"), "{}", text(&o));
}

/// The stand-in of `aoex` (specs/test/cli/fixtures/stand-in-aoex.sh): the
/// inventory's answers from the files of `dir`.
fn stand_in(e: &Estate, args: &[&str], dir: &std::path::Path) -> Output {
    e.cmd(args).env("AO_VIFT_AOEX", concat!(env!("CARGO_MANIFEST_DIR"), "/../specs/test/cli/fixtures/stand-in-aoex.sh")).env("STAND_IN", dir).output().unwrap()
}

fn json(o: &Output) -> serde_json::Value {
    serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("not JSON ({e}): {}", text(o)))
}

// tests: add host, update host, list hosts, show host, remove host
#[test]
fn the_host_register_is_kept_changed_and_emptied() {
    let e = Estate::new();
    let d = e.0.path().join("stand-in");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("platforms.json"), r#"{"platforms":[{"uri":"libvirt+ssh://kvm1/system","name":"kvm1-libvirt","kind":"vm","type":"libvirt","node":"","connected":true,"connection":"vvft","vms":2,"containers":0},{"uri":"podman:///user","name":"kvm1-podman","kind":"container","type":"podman","node":"","connected":false,"connection":"NOT CONNECTED: needs vcft","vms":0,"containers":1},{"uri":"libvirt+ssh://kvm2/system","name":"kvm2-libvirt","kind":"vm","type":"libvirt","node":"kvm2","connected":true,"connection":"vvft","vms":1,"containers":0}]}"#).unwrap();
    std::fs::write(d.join("workloads.json"), r#"{"workloads":[{"kind":"vm","name":"web1","state":"running","node":"kvm1","platform_name":"kvm1-libvirt","class":"lab","owner":"ada","labels":{"env":"prod"}},{"kind":"container","name":"cache","state":"exited","node":"kvm1","platform_name":"kvm1-podman","class":"service","owner":"","labels":{}},{"kind":"vm","name":"db1","state":"running","node":"kvm2","platform_name":"kvm2-libvirt","class":"","owner":"","labels":{}}],"not_collected":[]}"#).unwrap();
    // nothing registered: the list says so, a host that is none is refused by name
    let o = stand_in(&e, &["list", "hosts"], &d);
    assert!(o.status.success() && text(&o).contains("no host under management"), "{}", text(&o));
    let o = stand_in(&e, &["show", "host", "--name", "kvm1"], &d);
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
    assert!(text(&o).contains("host:kvm1 is not under management"), "{}", text(&o));
    // registered: with or without the prefix it is one host; twice is refused
    let o = stand_in(&e, &["add", "host", "--name", "host:kvm1", "--address", "root@kvm1.example", "--connection", "kvm1-podman", "--label", "env=prod", "--label", "site=fra1", "--output", "json"], &d);
    assert!(o.status.success(), "{}", text(&o));
    let v = json(&o);
    assert_eq!((v["host"].as_str(), v["address"].as_str(), v["labels"]["site"].as_str()), (Some("host:kvm1"), Some("root@kvm1.example"), Some("fra1")), "{v}");
    let o = stand_in(&e, &["add", "host", "--name", "kvm1"], &d);
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
    assert!(text(&o).contains("under management already"), "{}", text(&o));
    assert!(stand_in(&e, &["add", "host", "--name", "kvm2", "--label", "env=test"], &d).status.success());
    let o = stand_in(&e, &["add", "host", "--name", "kvm 3"], &d);
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
    // the register is the family's file, for its owner alone
    let reg = e.0.path().join("data/vift/hosts.json");
    assert!(reg.is_file(), "{}", reg.display());
    assert_eq!(std::os::unix::fs::PermissionsExt::mode(&std::fs::metadata(&reg).unwrap().permissions()) & 0o777, 0o600);
    // the list, and its label filter
    let v = json(&stand_in(&e, &["list", "hosts", "--output", "json"], &d));
    assert_eq!(v["hosts"].as_array().unwrap().iter().map(|h| h["name"].as_str().unwrap()).collect::<Vec<_>>(), ["kvm1", "kvm2"]);
    let v = json(&stand_in(&e, &["list", "hosts", "--label", "env=prod", "--output", "json"], &d));
    assert_eq!(v["hosts"].as_array().unwrap().len(), 1, "{v}");
    assert!(text(&stand_in(&e, &["list", "hosts"], &d)).contains("host:kvm2"));
    // changed: a label set, one taken away, the address; nothing given is refused
    let v = json(&stand_in(&e, &["update", "host", "--name", "kvm1", "--address", "kvm1.example:2222", "--label", "site=", "--label", "rack=r7", "--output", "json"], &d));
    assert_eq!((v["address"].as_str(), v["labels"]["rack"].as_str(), v["labels"].get("site")), (Some("kvm1.example:2222"), Some("r7"), None), "{v}");
    assert_eq!(v["connections"][0], "kvm1-podman", "the connections stay: {v}");
    assert_eq!(stand_in(&e, &["update", "host", "--name", "kvm1"], &d).status.code(), Some(1));
    assert_eq!(stand_in(&e, &["update", "host", "--name", "nowhere", "--address", "x"], &d).status.code(), Some(1));
    // one host: its record and the platforms on it — by the URI's host and by its connection
    let v = json(&stand_in(&e, &["show", "host", "--name", "host:kvm1", "--output", "json"], &d));
    assert_eq!(v["platforms"].as_array().unwrap().iter().map(|p| p["name"].as_str().unwrap()).collect::<Vec<_>>(), ["kvm1-libvirt", "kvm1-podman"], "{v}");
    assert!(text(&stand_in(&e, &["show", "host", "--name", "kvm1"], &d)).contains("kvm1-podman"));
    // removed: refused while the inventory lists workloads there, then with --force; a host with none goes
    let o = stand_in(&e, &["remove", "host", "--name", "kvm1"], &d);
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
    assert!(text(&o).contains("still runs 2 workload(s)") && text(&o).contains("vm web1"), "{}", text(&o));
    let v = json(&stand_in(&e, &["remove", "host", "--name", "kvm1", "--force", "true", "--output", "json"], &d));
    assert_eq!((v["removed"].as_bool(), v["workloads_left"].as_array().map(Vec::len)), (Some(true), Some(2)), "{v}");
    std::fs::write(d.join("workloads.json"), r#"{"workloads":[]}"#).unwrap();
    assert!(text(&stand_in(&e, &["remove", "host", "--name", "kvm2"], &d)).contains("host:kvm2 is out of management"));
    let v = json(&stand_in(&e, &["list", "hosts", "--output", "json"], &d));
    assert!(v["hosts"].as_array().unwrap().is_empty(), "{v}");
    // the inventory silent: what runs there is not known — refused, unless forced
    assert!(stand_in(&e, &["add", "host", "--name", "kvm9"], &d).status.success());
    std::fs::remove_file(d.join("workloads.json")).unwrap();
    let o = stand_in(&e, &["remove", "host", "--name", "kvm9"], &d);
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
    assert!(text(&o).contains("the inventory does not answer"), "{}", text(&o));
    assert!(stand_in(&e, &["remove", "host", "--name", "kvm9", "--force", "true"], &d).status.success());
}

// tests: list platforms, show platform, inventory, check host
#[test]
fn the_platforms_the_inventory_and_the_check_of_a_host() {
    let e = Estate::new();
    let d = e.0.path().join("stand-in");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("platforms.json"), r#"{"platforms":[{"uri":"libvirt+ssh://kvm1/system","name":"kvm1-libvirt","kind":"vm","type":"libvirt","node":"","connected":true,"connection":"vvft","vms":2,"containers":0},{"uri":"podman:///user","name":"kvm1-podman","kind":"container","type":"podman","node":"","connected":false,"connection":"NOT CONNECTED: needs vcft","vms":0,"containers":1},{"uri":"libvirt+ssh://kvm2/system","name":"kvm2-libvirt","kind":"vm","type":"libvirt","node":"kvm2","connected":true,"connection":"vvft","vms":1,"containers":0}]}"#).unwrap();
    std::fs::write(d.join("workloads.json"), r#"{"workloads":[{"kind":"vm","name":"web1","state":"running","node":"kvm1","platform_name":"kvm1-libvirt","class":"lab","owner":"ada","labels":{"env":"prod"}},{"kind":"container","name":"cache","state":"exited","node":"kvm1","platform_name":"kvm1-podman","class":"service","owner":"","labels":{}},{"kind":"vm","name":"db1","state":"running","node":"kvm2","platform_name":"kvm2-libvirt","class":"","owner":"","labels":{}}],"not_collected":[]}"#).unwrap();
    // a listener stands in for the host's address
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("127.0.0.1:{}", l.local_addr().unwrap().port());
    assert!(stand_in(&e, &["add", "host", "--name", "kvm1", "--address", &address, "--connection", "kvm1-libvirt", "--connection", "kvm1-podman"], &d).status.success());
    // every platform of both members; one host's; a host never registered is a node's name
    let v = json(&stand_in(&e, &["list", "platforms", "--output", "json"], &d));
    assert_eq!(v["platforms"].as_array().unwrap().len(), 3, "{v}");
    let v = json(&stand_in(&e, &["list", "platforms", "--host", "host:kvm1", "--output", "json"], &d));
    assert_eq!(v["platforms"].as_array().unwrap().iter().map(|p| p["name"].as_str().unwrap()).collect::<Vec<_>>(), ["kvm1-libvirt", "kvm1-podman"], "{v}");
    let v = json(&stand_in(&e, &["list", "platforms", "--host", "kvm2", "--output", "json"], &d));
    assert_eq!(v["platforms"][0]["name"], "kvm2-libvirt", "{v}");
    assert!(text(&stand_in(&e, &["list", "platforms"], &d)).lines().next().unwrap().starts_with("PLATFORM"));
    // one platform: by its URI or its name, with its member and its host
    let v = json(&stand_in(&e, &["show", "platform", "--platform", "podman:///user", "--output", "json"], &d));
    assert_eq!((v["member"].as_str(), v["host"].as_str(), v["connected"].as_bool()), (Some("vcft"), Some("host:kvm1"), Some(false)), "{v}");
    assert!(text(&stand_in(&e, &["show", "platform", "--platform", "kvm1-libvirt"], &d)).contains("member      vvft"));
    let o = stand_in(&e, &["show", "platform", "--platform", "hyperv://nowhere"], &d);
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
    assert!(text(&o).contains("aoex vift list platforms"), "{}", text(&o));
    // the combined inventory and its filters
    let names = |args: &[&str]| -> Vec<String> {
        let mut a = vec!["inventory"];
        a.extend(args);
        a.extend(["--output", "json"]);
        json(&stand_in(&e, &a, &d))["workloads"].as_array().unwrap().iter().map(|w| w["name"].as_str().unwrap().to_string()).collect()
    };
    assert_eq!(names(&[]), ["web1", "cache", "db1"]);
    assert_eq!(names(&["--host", "host:kvm1"]), ["web1", "cache"]);
    assert_eq!(names(&["--kind", "vm", "--state", "running"]), ["web1", "db1"]);
    assert_eq!(names(&["--kind", "container"]), ["cache"]);
    assert_eq!(names(&["--owner", "ao"]), ["cache"]);
    assert_eq!(names(&["--owner", "customer", "--label", "env=prod"]), ["web1"]);
    assert_eq!(stand_in(&e, &["inventory", "--owner", "nobody"], &d).status.code(), Some(1));
    assert!(text(&stand_in(&e, &["inventory", "--host", "kvm2"], &d)).contains("db1"));
    // the check: the address answers, one connection is connected, one is not → exit 1 with each named
    let o = stand_in(&e, &["check", "host", "--name", "kvm1", "--output", "json"], &d);
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
    let v = json(&o);
    let by: std::collections::BTreeMap<String, bool> = v["checks"].as_array().unwrap().iter().map(|c| (c["what"].as_str().unwrap().to_string(), c["ok"].as_bool().unwrap())).collect();
    assert_eq!(by.get(&format!("address {address}")), Some(&true), "{v}");
    assert_eq!((by.get("connection kvm1-libvirt"), by.get("connection kvm1-podman")), (Some(&true), Some(&false)), "{v}");
    // all good: exit 0
    assert!(stand_in(&e, &["update", "host", "--name", "kvm1", "--connection", "kvm1-libvirt"], &d).status.success());
    let o = stand_in(&e, &["check", "host", "--name", "kvm1"], &d);
    assert!(o.status.success() && text(&o).contains("answers on its address and every connection"), "{}", text(&o));
    // the address gone: exit 1; a setting that is no port is refused by name
    drop(l);
    assert_eq!(stand_in(&e, &["check", "host", "--name", "kvm1"], &d).status.code(), Some(1));
    let o = e.cmd(&["check", "host", "--name", "kvm1"]).env("AO_VIFT_HOSTS_CHECK_PORT", "ssh").output().unwrap();
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
    assert!(text(&o).contains("vift.hosts.check-port"), "{}", text(&o));
    // the inventory silent: the lists say so
    std::fs::remove_file(d.join("platforms.json")).unwrap();
    let o = stand_in(&e, &["list", "platforms"], &d);
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
    assert!(text(&o).contains("the inventory does not answer"), "{}", text(&o));
    let v = json(&stand_in(&e, &["show", "host", "--name", "kvm1", "--output", "json"], &d));
    assert!(v["platforms"].is_null() && v["inventory"].as_str().unwrap().starts_with("does not answer"), "{v}");
}
