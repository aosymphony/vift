//! THE COMMAND OF vift END TO END (hermetic: this package's binary only,
//! AO_HOME, AO_DATA, HOME and the users file under a temporary directory):
//!
//! * `--help` lists every command of the table, and `serve`;
//! * a command not built yet is refused with its catalogued message
//!   (VIFT1001E, its phase) and exit 2 — nothing is done;
//! * the built verbs answer: info, docs, config, check, members;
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
        assert!(t.lines().any(|l| l.trim_start().split_whitespace().next() == Some(verb)), "--help lacks {verb}:\n{t}");
    }
    assert!(t.contains("serve") && t.contains("policy"), "{t}");
}

#[test]
fn a_command_not_built_yet_is_refused_with_its_message() {
    let e = Estate::new();
    // the command, and the other order of its words (`host add`)
    for argv in [["add", "host"], ["host", "add"]] {
        let o = e.run(&argv);
        assert_eq!(o.status.code(), Some(2), "{}", text(&o));
        let t = text(&o);
        assert!(t.contains("VIFT1001E") && t.contains("not built yet (phase P1"), "{t}");
        assert!(o.stdout.is_empty(), "nothing on stdout: {t}");
    }
    // its help still shows the command
    let h = e.run(&["add", "host", "--help"]);
    assert!(h.status.success(), "{}", text(&h));
}

#[test]
fn info_lists_every_command_with_its_phase() {
    let e = Estate::new();
    let o = e.run(&["info", "--output", "json"]);
    assert!(o.status.success(), "{}", text(&o));
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(v["family"], FAMILY);
    let cmds = v["commands"].as_array().unwrap();
    assert!(cmds.iter().any(|c| c["built"] == true) && cmds.iter().any(|c| c["built"] == false), "{v}");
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

// tests: capacity, search
#[test]
fn search_and_capacity_ask_the_inventory() {
    let e = Estate::new();
    let asked = |args: &[&str]| text(&e.cmd(args).env("AOEX_AO_BIN", "/bin/echo").output().unwrap());
    assert!(asked(&["capacity", "--host", "host:n1", "--output", "json"]).contains("invt list capacity --node n1 --json"));
    assert!(asked(&["search", "--text", "web ao02"]).contains("invt list workloads --text web ao02"));
    let gone = e.cmd(&["capacity"]).env("AOEX_AO_BIN", "/nowhere/aoex").output().unwrap();
    assert!(gone.status.code() == Some(1) && text(&gone).contains("VIFT1011E"), "{}", text(&gone));
}
