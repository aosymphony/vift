//! `aoex vift apply workloads` — A DESIRED STATE of virtual machines and
//! containers, held in one file and brought about by the members' own
//! commands:
//!
//! ```yaml
//! workloads:
//!   - vm: libvirt+ssh://kvm1/system/web01
//!     image: vmimage://libvirt+ssh://kvm1/system/vms/base.qcow2
//!     cpus: 4
//!     memory: 8GiB
//!     label: {env: prod}
//!     state: running
//!   - container: podman+ssh://kvm1/user/cache
//!     image: docker.io/library/redis:7
//!     publish: ["6379:6379"]
//!   - vm: libvirt+ssh://kvm1/system/old01
//!     state: absent
//! ```
//!
//! A workload's keys are the flags of `aoex vvft create vm` and `aoex vcft
//! create container`, a list repeats the flag. Three ends of a workload:
//!
//! | it is | what is done |
//! |---|---|
//! | not there | made with every key of the file, then started where `state: running` |
//! | there | held to [`COMPARED`] — its CPUs, memory, labels, a container's image — and to its state; what differs is changed with `update`, `start`, `stop`, `resume` |
//! | `state: absent` | deleted where it is there (a running one is stopped by hand first, or by `state: stopped`) |
//!
//! The other keys (a disk, a NIC, a published port) are what a workload is
//! made with: they are not read back and never changed here, and the answer
//! names them ("not compared") — nobody reads them as "as they should be". A
//! workload no file names is left alone.
//!
//! BEFORE THE FIRST CHANGE every making, changing and deleting is asked of
//! its member as a dry run: one refused, and nothing is done. A change that
//! fails ends the run; what was done stays, and the next run goes on from
//! there. The member asks for its own rights at every call.

use std::collections::BTreeMap;

use clap::ArgMatches;
use serde_json::{json, Value};

use crate::hosts::Done;
use crate::onboard::{call, typed};

/// The keys held against a workload that is there.
pub const COMPARED: [&str; 4] = ["cpus", "memory", "label", "image"];
const STATES: [&str; 3] = ["running", "stopped", "absent"];

/// One workload of the file.
#[derive(Debug, Clone, PartialEq)]
pub struct Want {
    /// vm | container
    pub kind: &'static str,
    pub uri: String,
    /// flag → its values, in the order of the names
    pub keys: BTreeMap<String, Vec<String>>,
    pub labels: BTreeMap<String, String>,
    /// running | stopped | absent; empty = as it is
    pub state: String,
}

impl Want {
    fn member(&self) -> &'static str {
        if self.kind == "vm" { "vvft" } else { "vcft" }
    }
    fn command(&self, verb: &str) -> Vec<String> {
        [self.member(), verb, self.kind, &format!("--{}", self.kind), &self.uri].iter().map(|s| s.to_string()).collect()
    }
    /// The keys of a workload that is there which nobody holds against it.
    fn not_compared(&self) -> Vec<&str> {
        self.keys.keys().map(String::as_str).filter(|k| !COMPARED.contains(k) || (*k == "image" && self.kind == "vm")).collect()
    }
    fn one(&self, k: &str) -> Option<&str> {
        self.keys.get(k)?.first().map(String::as_str)
    }
}

/// A value of the file as a flag takes it.
fn text(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

/// The file read: every workload, or what is wrong with it and where.
pub fn parse(yaml: &str) -> Result<Vec<Want>, String> {
    let v: Value = serde_yaml::from_str(yaml).map_err(|e| e.to_string())?;
    let o = v.as_object().ok_or("the file holds `workloads:` and a list")?;
    if let Some(k) = o.keys().find(|k| *k != "workloads") {
        return Err(format!("{k}: the file holds `workloads:` alone"));
    }
    let list = v["workloads"].as_array().filter(|l| !l.is_empty()).ok_or("`workloads:` is a list with at least one workload")?;
    let mut out: Vec<Want> = Vec::new();
    for (i, w) in list.iter().enumerate() {
        let at = |why: String| format!("workload {}: {why}", i + 1);
        let o = w.as_object().ok_or_else(|| at("its keys and values, `vm:` or `container:` among them".into()))?;
        let (kind, uri) = match (o.get("vm").and_then(text), o.get("container").and_then(text)) {
            (Some(u), None) => ("vm", u),
            (None, Some(u)) => ("container", u),
            _ => return Err(at("one of `vm:` and `container:`, its endpoint URI".into())),
        };
        let uri = uri.trim().trim_end_matches('/').to_string();
        if !uri.contains("://") {
            return Err(at(format!("{uri}: an endpoint URI (libvirt+ssh://kvm1/system/web01, podman+ssh://kvm1/user/cache)")));
        }
        let at = |why: String| format!("{uri}: {why}");
        if out.iter().any(|x| x.uri == uri) {
            return Err(at("named twice".into()));
        }
        let mut want = Want { kind, uri: uri.clone(), keys: BTreeMap::new(), labels: BTreeMap::new(), state: String::new() };
        for (k, v) in o.iter().filter(|(k, _)| !["vm", "container"].contains(&k.as_str())) {
            match k.as_str() {
                "state" => {
                    want.state = text(v).unwrap_or_default();
                    if !STATES.contains(&want.state.as_str()) {
                        return Err(at(format!("state: one of {}", STATES.join(", "))));
                    }
                }
                "label" => {
                    let m = v.as_object().ok_or_else(|| at("label: a map (label: {env: prod})".into()))?;
                    for (k, v) in m {
                        want.labels.insert(k.clone(), text(v).ok_or_else(|| at(format!("label {k}: one value")))?);
                    }
                }
                "dry-run" | "output" | "yaml" | "approval" => return Err(at(format!("{k}: a parameter of the call, not of a workload"))),
                k if k.is_empty() || !k.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') => return Err(at(format!("{k}: no flag of create {kind}"))),
                k => {
                    let vals = match v {
                        Value::Array(a) => a.iter().map(text).collect::<Option<Vec<_>>>(),
                        o => text(o).map(|t| vec![t]),
                    };
                    want.keys.insert(k.to_string(), vals.ok_or_else(|| at(format!("{k}: a value or a list of values")))?);
                }
            }
        }
        out.push(want);
    }
    Ok(out)
}

fn mib(s: &str) -> Option<u64> {
    fndn_prim::value::Bytes::parse(s).ok().map(|b| b.get() / (1024 * 1024))
}

/// Is the image that runs the one asked for? A short name is the registry's
/// (`redis:7` is `docker.io/library/redis:7`).
fn same_image(want: &str, has: &str) -> bool {
    want == has || has.ends_with(&format!("/{want}"))
}

/// One change of a workload.
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    /// create | update | start | stop | resume | delete
    pub verb: &'static str,
    pub uri: String,
    /// what differs: `cpus: 2 → 4`
    pub why: String,
    pub call: Vec<String>,
}

/// THE DIFF of one workload against its row in the member's list (None: it
/// is not there).
pub fn diff(w: &Want, row: Option<&Value>) -> Result<Vec<Change>, String> {
    let change = |verb: &'static str, why: String, more: Vec<String>| {
        let mut call = w.command(verb);
        call.extend(more);
        Change { verb, uri: w.uri.clone(), why, call }
    };
    let flags = |keys: &mut dyn Iterator<Item = (&String, &Vec<String>)>| keys.flat_map(|(k, vs)| vs.iter().flat_map(move |v| [format!("--{k}"), v.clone()])).collect::<Vec<_>>();
    let label = |ls: &[(&String, &String)]| ls.iter().flat_map(|(k, v)| ["--label".to_string(), format!("{k}={v}")]).collect::<Vec<_>>();
    let Some(row) = row else {
        if w.state == "absent" {
            return Ok(Vec::new());
        }
        let mut f = flags(&mut w.keys.iter());
        f.extend(label(&w.labels.iter().collect::<Vec<_>>()));
        let mut out = vec![change("create", "it is not there".into(), f)];
        if w.state == "running" {
            out.push(change("start", "made, not started".into(), Vec::new()));
        }
        return Ok(out);
    };
    let state = row["state"].as_str().unwrap_or("").to_ascii_lowercase();
    let paused = matches!(state.as_str(), "paused" | "suspended");
    if w.state == "absent" {
        if state == "running" || paused {
            return Err(format!("{}: it is {state} — a running workload is not deleted: `state: stopped` first", w.uri));
        }
        return Ok(vec![change("delete", format!("it is there ({state})"), Vec::new())]);
    }
    let (mut why, mut f) = (Vec::new(), Vec::new());
    let mut differs = |k: &str, has: String, want: &str| {
        why.push(format!("{k}: {has} → {want}"));
        f.extend([format!("--{k}"), want.to_string()]);
    };
    // what the member does not say of it is not held against the file
    let says = |k: &str| row.get(k).is_some();
    if let Some(c) = w.one("cpus").filter(|_| says("cpus")) {
        let has = row["cpus"].as_f64();
        if has != c.parse::<f64>().ok() {
            differs("cpus", has.map_or("none".into(), |h| h.to_string()), c);
        }
    }
    if let Some(m) = w.one("memory").filter(|_| says("memory_mib") || says("memory_bytes")) {
        let has = row["memory_mib"].as_u64().or_else(|| row["memory_bytes"].as_u64().map(|b| b / (1024 * 1024)));
        let want = mib(m).ok_or_else(|| format!("{}: memory: {m} is no size (8GiB)", w.uri))?;
        if has != Some(want) {
            differs("memory", has.map_or("none".into(), |h| format!("{h} MiB")), m);
        }
    }
    if let (Some(i), "container") = (w.one("image"), w.kind) {
        let has = row["image"].as_str().unwrap_or("");
        if !same_image(i, has) {
            differs("image", has.to_string(), i);
        }
    }
    let ls: Vec<_> = w.labels.iter().filter(|(k, v)| row["labels"][k.as_str()].as_str() != Some(v.as_str())).collect();
    why.extend(ls.iter().map(|(k, v)| format!("label {k}: {} → {v}", row["labels"][k.as_str()].as_str().unwrap_or("none"))));
    f.extend(label(&ls));
    let mut out = Vec::new();
    if !why.is_empty() {
        out.push(change("update", why.join(", "), f));
    }
    match w.state.as_str() {
        "running" if paused => out.push(change("resume", format!("state: {state} → running"), Vec::new())),
        "running" if state != "running" => out.push(change("start", format!("state: {state} → running"), Vec::new())),
        "stopped" if state == "running" || paused => out.push(change("stop", format!("state: {state} → stopped"), Vec::new())),
        _ => {}
    }
    Ok(out)
}

/// What the members list: every workload's row by its URI, and the
/// platforms and engines that did not answer.
fn live(kinds: &[&str]) -> Result<(BTreeMap<String, Value>, Vec<(String, String)>), String> {
    let (mut rows, mut gone) = (BTreeMap::new(), Vec::new());
    for (kind, member, list, named) in [("vm", "vvft", "vms", "platform"), ("container", "vcft", "containers", "engine")] {
        if !kinds.contains(&kind) {
            continue;
        }
        let (ok, why, v) = call(&[member, "list", list, "--output", "json"].map(String::from));
        let l = v[list].as_array().filter(|_| ok).ok_or_else(|| format!("aoex {member} list {list}: {why}"))?;
        rows.extend(l.iter().filter_map(|r| Some((r["uri"].as_str()?.to_string(), r.clone()))));
        for u in v["unreached"].as_array().into_iter().flatten() {
            gone.push((u[named].as_str().unwrap_or("").to_string(), u["reason"].as_str().unwrap_or("").to_string()));
        }
    }
    Ok((rows, gone))
}

/// `apply workloads`.
pub fn run(m: &ArgMatches) -> Result<Done, String> {
    let file = m.try_get_one::<String>("file").ok().flatten().map(|v| v.trim().to_string()).unwrap_or_default();
    let dry = m.try_get_one::<bool>("dry-run").ok().flatten().copied().unwrap_or(false);
    let yaml = std::fs::read_to_string(&file).map_err(|e| format!("--file {file}: {e}"))?;
    let wants = parse(&yaml).map_err(|e| format!("--file {file}: {e}"))?;
    let (mut rows, gone) = live(&wants.iter().map(|w| w.kind).collect::<Vec<_>>())?;
    let mut changes = Vec::new();
    let mut same = 0usize;
    let mut open: Vec<(String, Vec<&str>)> = Vec::new();
    for w in &wants {
        // a workload whose platform is silent is not known to be missing
        if let Some((p, why)) = gone.iter().find(|(p, _)| !p.is_empty() && !rows.contains_key(&w.uri) && w.uri.starts_with(&format!("{p}/"))) {
            return Err(format!("{}: {p} is not reached ({why}) — nothing was changed", w.uri));
        }
        // a list that leaves its CPUs and memory out: the workload is shown
        if let Some(row) = rows.get_mut(&w.uri).filter(|r| (w.keys.contains_key("cpus") || w.keys.contains_key("memory")) && r.get("cpus").is_none()) {
            let mut a = w.command("show");
            a.extend(["--output", "json"].map(String::from));
            let (ok, why, v) = call(&a);
            // not shown is not "as it should be"
            if !ok {
                return Err(format!("{}: its CPUs and memory are not known ({why}) — nothing was changed", w.uri));
            }
            for k in ["cpus", "memory_mib", "memory_bytes"] {
                if let Some(x) = v.get(k) {
                    row[k] = x.clone();
                }
            }
        }
        let d = diff(w, rows.get(&w.uri))?;
        same += usize::from(d.is_empty());
        if rows.contains_key(&w.uri) && w.state != "absent" && !w.not_compared().is_empty() {
            open.push((w.uri.clone(), w.not_compared()));
        }
        changes.extend(d);
    }
    // EVERY CALL ASKED FIRST: one the member refuses, and nothing is done (the power of a workload that is not there yet cannot be asked)
    let mut refused = Vec::new();
    for c in changes.iter().filter(|c| matches!(c.verb, "create" | "update" | "delete")) {
        let mut a = c.call.clone();
        a.extend(["--dry-run", "true"].map(String::from));
        let (ok, why, _) = call(&a);
        if !ok {
            refused.push(format!("{} {}: {why}", c.verb, c.uri));
        }
    }
    let mut done = 0usize;
    let mut failed = None;
    if !dry && refused.is_empty() {
        for c in &changes {
            let (ok, why, _) = call(&c.call);
            if !ok {
                failed = Some(format!("{} {}: {why}", c.verb, c.uri));
                break;
            }
            done += 1;
        }
    }
    let ok = refused.is_empty() && failed.is_none();
    let n = changes.len();
    let mut head = if dry { format!("DRY RUN — {n} change(s), {same} workload(s) as they should be; nothing is changed") } else { format!("{done} of {n} change(s) made, {same} workload(s) as they should be") };
    if !refused.is_empty() {
        head = format!("{} change(s) refused, nothing is changed:\n  {}", refused.len(), refused.join("\n  "));
    } else if let Some(f) = &failed {
        head = format!("{f}\n{head} — what was done stays; run it again when the cause is gone");
    }
    let body: String = changes.iter().map(|c| format!("\n{:<7} {}  ({})\n        {}", c.verb, c.uri, c.why, typed(&c.call))).collect();
    let unread: String = open.iter().map(|(u, k)| format!("\nnot compared {u}: {} (used only when it is made)", k.join(", "))).collect();
    let list: Vec<Value> = changes.iter().enumerate().map(|(i, c)| json!({ "change": c.verb, "workload": c.uri, "why": c.why, "call": typed(&c.call), "done": i < done })).collect();
    Ok(Done { json: json!({ "ok": ok, "dry_run": dry, "file": file, "workloads": wants.len(), "same": same, "changes": list, "changed": done, "refused": refused, "failed": failed, "not_compared": open.iter().map(|(u, k)| json!({ "workload": u, "keys": k })).collect::<Vec<_>>() }), text: format!("{head}{body}{unread}"), ok })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "
workloads:
  - vm: libvirt+ssh://kvm1/system/web01
    image: vmimage://libvirt+ssh://kvm1/system/vms/base.qcow2
    cpus: 4
    memory: 8GiB
    disk: [20GiB, 'vms:40GiB']
    label: {env: prod, tier: web}
    state: running
  - container: podman://kvm1/cache/
    image: redis:7
    cpus: 0.5
    memory: 256MiB
";

    fn verbs(c: &[Change]) -> Vec<(&str, &str)> {
        c.iter().map(|c| (c.verb, c.why.as_str())).collect()
    }

    // tests: apply workloads
    #[test]
    fn a_file_is_its_workloads_or_says_what_is_wrong() {
        let w = parse(FILE).unwrap();
        assert_eq!((w[0].kind, w[0].state.as_str(), w[1].uri.as_str(), w[1].state.as_str()), ("vm", "running", "podman://kvm1/cache", ""));
        assert_eq!(w[0].keys["disk"], ["20GiB", "vms:40GiB"]);
        for (bad, why) in [
            ("workloads: []", "at least one"),
            ("vms: []", "`workloads:` alone"),
            ("workloads: [{image: x}]", "one of `vm:` and `container:`"),
            ("workloads: [{vm: web01}]", "an endpoint URI"),
            ("workloads: [{vm: 'a://b/c', state: up}]", "state: one of running, stopped, absent"),
            ("workloads: [{vm: 'a://b/c'}, {vm: 'a://b/c'}]", "named twice"),
            ("workloads: [{vm: 'a://b/c', dry-run: true}]", "a parameter of the call"),
            ("workloads: [{vm: 'a://b/c', cpus: {a: 1}}]", "a value or a list"),
        ] {
            let e = parse(bad).unwrap_err();
            assert!(e.contains(why), "{bad}: {e}");
        }
    }

    // tests: apply workloads
    #[test]
    fn a_workload_that_is_not_there_is_made_and_started() {
        let w = parse(FILE).unwrap();
        let c = diff(&w[0], None).unwrap();
        assert_eq!(verbs(&c), [("create", "it is not there"), ("start", "made, not started")]);
        assert_eq!(typed(&c[0].call), "aoex vvft create vm --vm libvirt+ssh://kvm1/system/web01 --cpus 4 --disk 20GiB --disk vms:40GiB --image vmimage://libvirt+ssh://kvm1/system/vms/base.qcow2 --memory 8GiB --label env=prod --label tier=web");
        assert_eq!(verbs(&diff(&w[1], None).unwrap()), [("create", "it is not there")], "no state: made as create makes it");
    }

    // tests: apply workloads
    #[test]
    fn a_workload_that_is_there_changes_only_where_it_differs() {
        let w = parse(FILE).unwrap();
        let row = json!({ "state": "running", "cpus": 4, "memory_mib": 8192, "labels": { "env": "prod", "tier": "web", "more": "kept" } });
        assert!(diff(&w[0], Some(&row)).unwrap().is_empty());
        // what is not held against it is named, not called right
        assert_eq!((w[0].not_compared(), w[1].not_compared()), (vec!["disk", "image"], vec![]));
        let row = json!({ "state": "shut off", "cpus": 2, "memory_mib": 8192, "labels": { "env": "test" } });
        let c = diff(&w[0], Some(&row)).unwrap();
        assert_eq!(verbs(&c), [("update", "cpus: 2 → 4, label env: test → prod, label tier: none → web"), ("start", "state: shut off → running")]);
        assert_eq!(typed(&c[0].call), "aoex vvft update vm --vm libvirt+ssh://kvm1/system/web01 --cpus 4 --label env=prod --label tier=web");
        let row = json!({ "state": "exited", "image": "docker.io/library/redis:7", "cpus": 0.5, "memory_bytes": 268435456u64 });
        assert!(diff(&w[1], Some(&row)).unwrap().is_empty(), "the short name is the registry's image, and no state was asked");
        let row = json!({ "state": "running", "image": "docker.io/library/redis:6", "cpus": 0.5, "memory_bytes": 268435456u64 });
        assert_eq!(verbs(&diff(&w[1], Some(&row)).unwrap()), [("update", "image: docker.io/library/redis:6 → redis:7")]);
    }

    // tests: apply workloads
    #[test]
    fn a_running_workload_is_never_deleted() {
        let w = parse("workloads: [{vm: 'a://b/c', state: absent}, {vm: 'a://b/d', state: stopped}]").unwrap();
        assert!(diff(&w[0], None).unwrap().is_empty());
        assert_eq!(verbs(&diff(&w[0], Some(&json!({ "state": "shut off" }))).unwrap()), [("delete", "it is there (shut off)")]);
        assert!(diff(&w[0], Some(&json!({ "state": "running" }))).unwrap_err().contains("is not deleted"));
        assert_eq!(verbs(&diff(&w[1], Some(&json!({ "state": "paused" }))).unwrap()), [("stop", "state: paused → stopped")]);
    }
}
