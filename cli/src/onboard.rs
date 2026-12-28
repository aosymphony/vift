//! `aoex vift onboard host` — A HOST TAKEN UNDER MANAGEMENT IN ONE RUN:
//! six steps in their order, each a command that exists on its own.
//!
//! | step | what it does | the command behind it |
//! |---|---|---|
//! | register | the host enters the suite's register | `aoex vift add host` |
//! | check | its address answers | `aoex vift check host` |
//! | discover | what the host serves and talks to becomes assets | `aoex disc discover connections ssh --apply true` |
//! | ingest | its platforms and engines enter the inventory and are bound to the host | `aoex vvft add platform`, `aoex vcft add engine` |
//! | probe | each platform and engine is asked whether it runs | `aoex vvft probe platform`, `aoex vcft probe engine` |
//! | monitor | monitoring's asset register is written anew: the watch derives the host's checks | `aoex disc export moni` |
//!
//! A step that fails ends the run: the steps after it are not run and are
//! named so; what was done stays done and the run can be repeated — a host
//! under management already and a platform the inventory lists already are
//! passed over. `--steps` runs some of them; `--dry-run true` runs none and
//! says every call.

use std::time::Duration;

use clap::ArgMatches;
use serde_json::{json, Value};

use crate::hosts::{self, Done};

/// The steps, in their order.
pub const STEPS: &[&str] = &["register", "check", "discover", "ingest", "probe", "monitor"];

/// One step's end.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub step: &'static str,
    /// ok | failed | skipped | would | not run
    pub outcome: &'static str,
    pub detail: String,
    /// the commands of the step, as a person would type them
    pub calls: Vec<String>,
}

impl Step {
    fn json(&self) -> Value {
        json!({ "step": self.step, "outcome": self.outcome, "detail": self.detail, "calls": self.calls })
    }
}

/// `--steps`: some of the steps, in the order of the run; empty = all.
pub fn steps_of(given: &str) -> Result<Vec<&'static str>, String> {
    let g = given.trim();
    if g.is_empty() || g == "all" {
        return Ok(STEPS.to_vec());
    }
    let mut want = Vec::new();
    for w in g.split(',').map(str::trim).filter(|w| !w.is_empty()) {
        match STEPS.iter().find(|s| **s == w) {
            Some(s) => want.push(*s),
            None => return Err(format!("--steps {w}: a step is one of {} — several with commas, empty = all", STEPS.join(", "))),
        }
    }
    Ok(STEPS.iter().copied().filter(|s| want.contains(s)).collect())
}

/// A platform or engine named on the call: its member, its URI and the
/// name it gets in the inventory (`<host>-<provider>`, numbered when two
/// are of one provider).
#[derive(Debug, Clone, PartialEq)]
pub struct Connection {
    pub member: &'static str,
    pub uri: String,
    pub name: String,
}

pub fn connections(host: &str, platforms: &[String], engines: &[String]) -> Result<Vec<Connection>, String> {
    let mut out: Vec<Connection> = Vec::new();
    for (member, flag, uris) in [("vvft", "--platform", platforms), ("vcft", "--engine", engines)] {
        for u in uris {
            let scheme = u.split_once("://").map(|(s, _)| s).filter(|s| !s.is_empty()).ok_or_else(|| format!("{flag} {u}: an endpoint URI (libvirt+ssh://kvm1/system, podman://kvm1)"))?;
            if out.iter().any(|c| c.uri == *u) {
                return Err(format!("{flag} {u}: named twice"));
            }
            let provider = scheme.split('+').next().unwrap_or(scheme);
            let base = format!("{host}-{provider}");
            let n = out.iter().filter(|c| c.name == base || c.name.starts_with(&format!("{base}-"))).count();
            out.push(Connection { member, uri: u.clone(), name: if n == 0 { base } else { format!("{base}-{}", n + 1) } });
        }
    }
    Ok(out)
}

/// An address as ssh takes it: without a port (`root@kvm1.example:22` → `root@kvm1.example`).
pub fn ssh_target(address: &str) -> String {
    match address.rsplit_once(':') {
        Some((h, p)) if !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()) && !h.contains("://") => h.to_string(),
        _ => address.to_string(),
    }
}

/// A command of another family: (it ended well, its last line or its answer).
pub(crate) fn call(args: &[String]) -> (bool, String, Value) {
    let via = hosts::aoex();
    let Some((prog, pre)) = via.split_first() else {
        return (false, "no program".into(), Value::Null);
    };
    let done = fndn_prim::call::Call::program(prog).args(pre).args(args).timeout(Duration::from_secs(600)).run();
    match done.exit() {
        Some(e) => {
            let out = e.stdout_text();
            let v: Value = serde_json::from_str(out.trim()).unwrap_or(Value::Null);
            let said = if e.success() { out } else { e.stderr_text() };
            (e.success(), said.trim().lines().last().unwrap_or(if e.success() { "done" } else { "no reason given" }).to_string(), v)
        }
        None => (false, format!("{prog}: {done:?}"), Value::Null),
    }
}

fn words(args: &[&str]) -> Vec<String> {
    args.iter().map(|s| s.to_string()).collect()
}

pub(crate) fn typed(args: &[String]) -> String {
    format!("aoex {}", args.iter().map(|a| if a.contains(' ') { format!("'{a}'") } else { a.clone() }).collect::<Vec<_>>().join(" "))
}

/// The first `state` an answer names.
fn state_in(v: &Value) -> Option<String> {
    match v {
        Value::Object(o) => o.get("state").and_then(Value::as_str).map(str::to_string).or_else(|| o.values().find_map(state_in)),
        Value::Array(a) => a.iter().find_map(state_in),
        _ => None,
    }
}

/// Where monitoring's asset register lies.
fn moni_assets() -> String {
    let f = fndn_prim::place::Family::new("moni").expect("a family name");
    fndn_prim::place::Roots::now().data_of(&f).join("assets.json").display().to_string()
}

/// THE PLAN: every step's commands, from the call alone (what a dry run says).
pub fn plan(name: &str, address: &str, labels: &[String], given: &[Connection], assets: &str) -> Vec<(&'static str, Vec<Vec<String>>)> {
    let mut register = words(&["vift", "add", "host", "--name", name]);
    if !address.is_empty() {
        register.extend(words(&["--address", address]));
    }
    for l in labels {
        register.extend(words(&["--label", l]));
    }
    let ingest = given
        .iter()
        .map(|c| {
            let mut a = if c.member == "vvft" { words(&["vvft", "add", "platform", "--platform", &c.uri, "--name", &c.name]) } else { words(&["vcft", "add", "engine", "--engine", &c.uri, "--name", &c.name]) };
            for l in labels {
                a.extend(words(&["--label", l]));
            }
            a
        })
        .collect();
    let probe = given.iter().map(|c| if c.member == "vvft" { words(&["vvft", "probe", "platform", "--platform", &c.uri, "--output", "json"]) } else { words(&["vcft", "probe", "engine", "--engine", &c.uri, "--output", "json"]) }).collect();
    vec![
        ("register", vec![register]),
        ("check", vec![words(&["vift", "check", "host", "--name", name])]),
        ("discover", if address.is_empty() { Vec::new() } else { vec![words(&["disc", "discover", "connections", "ssh", "--host", &ssh_target(address), "--apply", "true", "--output", "json"])] }),
        ("ingest", ingest),
        ("probe", probe),
        ("monitor", vec![words(&["disc", "export", "moni", "--output-file", assets])]),
    ]
}

/// `onboard host`.
pub fn run(m: &ArgMatches) -> Result<Done, String> {
    let one = |k: &str| m.try_get_one::<String>(k).ok().flatten().map(|v| v.trim().to_string()).unwrap_or_default();
    let many = |k: &str| -> Vec<String> { m.try_get_many::<String>(k).ok().flatten().into_iter().flatten().map(|v| v.trim().to_string()).filter(|v| !v.is_empty()).collect() };
    let dry = m.try_get_one::<bool>("dry-run").ok().flatten().copied().unwrap_or(false);
    let name = hosts::host_name(&one("name"))?;
    let want = steps_of(&one("steps"))?;
    let labels = many("label");
    hosts::labels(&labels)?;
    let given = connections(&name, &many("platform"), &many("engine"))?;
    let registered = hosts::read()?.into_iter().find(|h| h.name == name);
    let address = if one("address").is_empty() { registered.as_ref().map(|h| h.address.clone()).unwrap_or_default() } else { one("address") };
    let assets = moni_assets();
    let plan = plan(&name, &address, &labels, &given, &assets);

    let mut steps: Vec<Step> = Vec::new();
    let mut failed = false;
    for (step, calls) in plan {
        let typed_calls: Vec<String> = calls.iter().map(|c| typed(c)).collect();
        let mut end = |outcome: &'static str, detail: String, calls: Vec<String>| steps.push(Step { step, outcome, detail, calls });
        if !want.contains(&step) {
            end("skipped", "not among --steps".into(), Vec::new());
            continue;
        }
        if failed {
            end("not run", "a step before it failed".into(), typed_calls);
            continue;
        }
        // what needs no call, said the same in a dry run
        match step {
            "register" if registered.is_some() => {
                end("ok", format!("host:{name} is under management already"), Vec::new());
                continue;
            }
            "discover" if calls.is_empty() => {
                end("skipped", format!("host:{name} has no address to discover over — give --address"), Vec::new());
                continue;
            }
            "ingest" | "probe" if calls.is_empty() => {
                end("skipped", "no --platform and no --engine named".into(), Vec::new());
                continue;
            }
            _ => {}
        }
        if dry {
            end("would", "DRY RUN — not run".into(), typed_calls);
            continue;
        }
        let (ok, detail) = match step {
            "register" => match hosts::run("add host", m).unwrap_or_else(|| Err("add host is not built".into())) {
                Ok(d) => (d.ok, d.text.lines().next().unwrap_or("").to_string()),
                Err(e) => (false, e),
            },
            "check" => match hosts::run("check host", m).unwrap_or_else(|| Err("check host is not built".into())) {
                Ok(d) => {
                    let why = d.json["checks"].as_array().and_then(|c| c.iter().find(|c| c["ok"] == false)).map(|c| format!("{}: {}", c["what"].as_str().unwrap_or(""), c["detail"].as_str().unwrap_or("")));
                    (d.ok, why.unwrap_or_else(|| "it answers on its address and every connection".into()))
                }
                Err(e) => (false, e),
            },
            "ingest" => {
                // a platform the inventory lists already keeps its row and its name
                let known = hosts::platform_rows().unwrap_or_default();
                let mut names: Vec<String> = Vec::new();
                let mut said: Vec<String> = Vec::new();
                let mut ok = true;
                for (c, args) in given.iter().zip(&calls) {
                    if let Some(p) = known.iter().find(|p| p["uri"].as_str() == Some(c.uri.as_str())) {
                        let n = p["name"].as_str().filter(|n| !n.is_empty()).unwrap_or(&c.uri).to_string();
                        said.push(format!("{} is in the inventory already ({n})", c.uri));
                        names.push(n);
                        continue;
                    }
                    let (done, why, _) = call(args);
                    if !done {
                        ok = false;
                        said.push(format!("{}: {why}", c.uri));
                        break;
                    }
                    said.push(format!("{} registered as {}", c.uri, c.name));
                    names.push(c.name.clone());
                }
                if !names.is_empty() {
                    match hosts::connect(&name, &names) {
                        Ok(n) => said.push(format!("{n} connection(s) bound to host:{name}")),
                        Err(e) => {
                            ok = false;
                            said.push(e);
                        }
                    }
                }
                (ok, said.join("; "))
            }
            "probe" => {
                let mut said: Vec<String> = Vec::new();
                let mut ok = true;
                for (c, args) in given.iter().zip(&calls) {
                    let (done, why, v) = call(args);
                    let state = state_in(&v).unwrap_or_else(|| if done { "answered".into() } else { why.clone() });
                    if !done || !matches!(state.as_str(), "running" | "answered") {
                        ok = false;
                    }
                    said.push(format!("{}: {state}", c.uri));
                }
                (ok, said.join("; "))
            }
            _ => {
                let (done, why, _) = call(&calls[0]);
                (done, why)
            }
        };
        failed = !ok;
        end(if ok { "ok" } else { "failed" }, detail, typed_calls);
    }
    let ok = !failed;
    let body: Vec<String> = steps.iter().map(|s| format!("{:<8}  {:<7}  {}{}", s.step, s.outcome, s.detail, s.calls.iter().map(|c| format!("\n          {c}")).collect::<String>())).collect();
    let head = if dry {
        format!("DRY RUN — host:{name} would be taken under management, nothing is changed")
    } else if ok {
        format!("host:{name} is under management")
    } else {
        format!("host:{name}: the step {} failed — what was done stays; run it again when the cause is gone", steps.iter().find(|s| s.outcome == "failed").map_or("", |s| s.step))
    };
    Ok(Done { json: json!({ "host": format!("host:{name}"), "dry_run": dry, "ok": ok, "steps": steps.iter().map(Step::json).collect::<Vec<_>>() }), text: format!("{head}\n{}", body.join("\n")), ok })
}

#[cfg(test)]
mod tests {
    use super::*;

    // tests: onboard host
    #[test]
    fn the_steps_in_their_order_and_some_of_them() {
        assert_eq!(steps_of("").unwrap(), STEPS);
        assert_eq!(steps_of("probe, register").unwrap(), ["register", "probe"], "the run's order, not the call's");
        assert!(steps_of("register,fly").unwrap_err().contains("--steps fly"));
    }

    // tests: onboard host
    #[test]
    fn the_platforms_and_engines_get_the_hosts_name() {
        let c = connections("kvm1", &["libvirt+ssh://kvm1/system".into(), "libvirt+ssh://kvm1/session".into()], &["podman://kvm1".into()]).unwrap();
        assert_eq!(c.iter().map(|c| (c.member, c.name.as_str())).collect::<Vec<_>>(), [("vvft", "kvm1-libvirt"), ("vvft", "kvm1-libvirt-2"), ("vcft", "kvm1-podman")]);
        assert!(connections("kvm1", &["kvm1".into()], &[]).unwrap_err().contains("an endpoint URI"));
        assert!(connections("kvm1", &["pve://p:8006".into(), "pve://p:8006".into()], &[]).unwrap_err().contains("named twice"));
        assert_eq!(ssh_target("root@kvm1.example:2222"), "root@kvm1.example");
        assert_eq!(ssh_target("root@kvm1.example"), "root@kvm1.example");
    }

    // tests: onboard host
    #[test]
    fn the_plan_names_every_steps_commands() {
        let given = connections("kvm1", &["libvirt+ssh://kvm1/system".into()], &["podman://kvm1".into()]).unwrap();
        let p = plan("kvm1", "root@kvm1.example:22", &["env=prod".into()], &given, "/dat/ao/moni/assets.json");
        assert_eq!(p.iter().map(|(s, _)| *s).collect::<Vec<_>>(), STEPS);
        let typed_of = |i: usize| p[i].1.iter().map(|c| typed(c)).collect::<Vec<_>>();
        assert_eq!(typed_of(0), ["aoex vift add host --name kvm1 --address root@kvm1.example:22 --label env=prod"]);
        assert_eq!(typed_of(1), ["aoex vift check host --name kvm1"]);
        assert_eq!(typed_of(2), ["aoex disc discover connections ssh --host root@kvm1.example --apply true --output json"]);
        assert_eq!(typed_of(3), ["aoex vvft add platform --platform libvirt+ssh://kvm1/system --name kvm1-libvirt --label env=prod", "aoex vcft add engine --engine podman://kvm1 --name kvm1-podman --label env=prod"]);
        assert_eq!(typed_of(4), ["aoex vvft probe platform --platform libvirt+ssh://kvm1/system --output json", "aoex vcft probe engine --engine podman://kvm1 --output json"]);
        assert_eq!(typed_of(5), ["aoex disc export moni --output-file /dat/ao/moni/assets.json"]);
        // no address: nothing to discover over
        assert!(plan("kvm1", "", &[], &[], "x")[2].1.is_empty());
        assert_eq!(state_in(&json!({ "platforms": [{ "platform": "u", "state": "running" }] })).as_deref(), Some("running"));
    }
}
