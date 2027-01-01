//! THE HOSTS UNDER MANAGEMENT, THE PLATFORMS ON THEM AND THE COMBINED
//! INVENTORY — the suite's own lists.
//!
//! - **The host register** (`add | update | remove | list | show | check
//!   host`): a host is a machine under management with its address, its
//!   connections (the names of the platforms and engines registered for it
//!   with the members) and its labels. The register is
//!   `vift/hosts.json` in the estate store, `$AO_DATA/vift/hosts.json` on a
//!   node of its own ([`crate::store`]; 0600), changed under its lock; both
//!   members name a host `host:<name>`.
//! - **The platforms** (`list platforms`, `show platform`) and **the
//!   inventory** (`inventory`) are the estate inventory's (`aoex estm list
//!   platforms | workloads`): the one list of both members, filtered here by
//!   host, label, kind, state and owner.
//!
//! vift never acts on a host itself: `check host` opens one TCP connection
//! to the host's address and reads the connections' state from the
//! inventory. `AO_VIFT_AOEX` names a stand-in for `aoex` in tests.

use std::collections::BTreeMap;
use std::io::Write;
use std::net::ToSocketAddrs;
use std::os::unix::fs::OpenOptionsExt;
use std::time::Duration;

use clap::ArgMatches;
use serde_json::{json, Value};

/// The setting `vift.hosts.check-port`: the port `check host` connects to
/// when the host's address names none.
pub const CHECK_PORT_ENV: &str = "AO_VIFT_HOSTS_CHECK_PORT";
pub const CHECK_PORT_DEFAULT: u16 = 22;
/// The setting `vift.hosts.check-timeout`: seconds `check host` waits for
/// the connection.
pub const CHECK_TIMEOUT_ENV: &str = "AO_VIFT_HOSTS_CHECK_TIMEOUT";
pub const CHECK_TIMEOUT_DEFAULT: u64 = 5;

/// A host under management.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Host {
    pub name: String,
    pub address: String,
    pub connections: Vec<String>,
    pub labels: BTreeMap<String, String>,
    /// the host's asset in asum: its id (hex), empty = not bound
    pub asset: String,
    /// seconds since the epoch
    pub added: u64,
    pub updated: u64,
}

impl Host {
    pub fn to_json(&self) -> Value {
        json!({
            "host": format!("host:{}", self.name),
            "name": self.name,
            "address": self.address,
            "connections": self.connections,
            "labels": self.labels,
            "asset": if self.asset.is_empty() { Value::Null } else { json!(self.asset) },
            "added": self.added,
            "updated": self.updated,
        })
    }

    fn of_json(v: &Value) -> Option<Host> {
        Some(Host {
            name: v["name"].as_str()?.to_string(),
            address: v["address"].as_str().unwrap_or_default().to_string(),
            connections: v["connections"].as_array().map(|a| a.iter().filter_map(|c| c.as_str().map(str::to_string)).collect()).unwrap_or_default(),
            labels: v["labels"].as_object().map(|o| o.iter().filter_map(|(k, v)| v.as_str().map(|v| (k.clone(), v.to_string()))).collect()).unwrap_or_default(),
            asset: v["asset"].as_str().unwrap_or_default().to_string(),
            added: v["added"].as_u64().unwrap_or(0),
            updated: v["updated"].as_u64().unwrap_or(0),
        })
    }

    fn labels_text(&self) -> String {
        if self.labels.is_empty() {
            "—".into()
        } else {
            self.labels.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join(",")
        }
    }
}

/// `host:kvm1` and `kvm1` name the same host; a name is letters, digits,
/// `.`, `_` and `-`.
pub fn host_name(given: &str) -> Result<String, String> {
    let n = given.trim().trim_start_matches("host:");
    if n.is_empty() {
        return Err("--name: the host's name".into());
    }
    if !n.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-')) {
        return Err(format!("--name {given}: a host's name is letters, digits, `.`, `_` and `-`"));
    }
    Ok(n.to_string())
}

/// How `--asset` names a asum asset: (`aoex asum show`'s flag, its value).
pub fn asset_ref(given: &str) -> Result<(&'static str, String), String> {
    let g = given.trim();
    let bad = || format!("--asset {given}: id:<hex>, code:<namespace>:<code> or serial:<maker>:<serial>");
    let (kind, rest) = g.split_once(':').ok_or_else(bad)?;
    let rest = rest.trim();
    match kind {
        "id" if rest.len() >= 4 && rest.chars().all(|c| c.is_ascii_hexdigit()) => Ok(("--id", rest.to_ascii_lowercase())),
        "code" | "serial" if rest.split_once(':').is_some_and(|(a, b)| !a.trim().is_empty() && !b.trim().is_empty()) && !rest.chars().any(char::is_control) => Ok((if kind == "code" { "--code" } else { "--serial" }, rest.to_string())),
        _ => Err(bad()),
    }
}

/// Ask asum for an asset: `aoex asum show <flag> <value> --output json` —
/// (its id, name, class, class title, gaps).
pub fn asset_of(flag: &str, value: &str) -> Result<Value, String> {
    let via = aoex();
    let (prog, pre) = via.split_first().ok_or("no program")?;
    let done = fndn_prim::call::Call::program(prog).args(pre).args(["asum", "show", flag, value, "--output", "json"]).timeout(Duration::from_secs(120)).run();
    let e = done.exit().ok_or_else(|| format!("{prog}: {done:?}"))?;
    if !e.success() {
        let why = e.stderr_text();
        return Err(why.trim().lines().last().unwrap_or("no reason given").to_string());
    }
    let v: Value = serde_json::from_str(e.stdout_text().trim()).map_err(|err| format!("`aoex asum show`: not JSON ({err})"))?;
    if v["id"].as_str().unwrap_or_default().is_empty() {
        return Err("`aoex asum show` names no id".into());
    }
    Ok(json!({ "id": v["id"], "name": v["name"], "class": v["class"], "class_title": v["class_title"], "gaps": v["gaps"] }))
}

/// `--asset` resolved: the asset's id, and what asum says of it; refused
/// where another host is bound to it already.
fn bind(given: &str, name: &str, hosts: &[Host]) -> Result<(String, Value), String> {
    let (flag, value) = asset_ref(given)?;
    let a = asset_of(flag, &value).map_err(|why| format!("--asset {given}: asum does not name it ({why})"))?;
    let id = a["id"].as_str().unwrap_or_default().to_string();
    if let Some(o) = hosts.iter().find(|h| h.asset == id && h.name != name) {
        return Err(format!("--asset {given}: the asset {id} is host:{}'s — one asset, one host under management", o.name));
    }
    Ok((id, a))
}

/// WHO ASKED: the account the access check named, else the run's user, else the OS user.
pub(crate) fn caller() -> String {
    command_spec::access::checked_caller()
        .map(|c| c.0)
        .or_else(|| ["AO_USER", "USER", "LOGNAME"].iter().find_map(|k| std::env::var(k).ok()))
        .map(|u| u.trim().to_string())
        .filter(|u| !u.is_empty())
        .unwrap_or_else(|| "unknown".into())
}

/// THE BINDING'S AUDIT: every change of a host's asset — when (seconds since the epoch), who, the
/// command, the host, the asset before and after — appended to
/// `hosts-audit.jsonl` beside the register (0600; nothing in it is ever changed).
/// A record that cannot be written fails the command after the change is
/// kept: the message names the file.
pub fn audit_asset(command: &str, host: &str, before: &str, after: &str) -> Result<(), String> {
    let d = dir()?;
    std::fs::create_dir_all(&d).map_err(|e| format!("{}: {e}", d.display()))?;
    let p = d.join("hosts-audit.jsonl");
    let at = now();
    let line = json!({ "at": at, "by": caller(), "command": command, "host": format!("host:{host}"), "asset_before": if before.is_empty() { Value::Null } else { json!(before) }, "asset_after": if after.is_empty() { Value::Null } else { json!(after) } });
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o600)
        .open(&p)
        .and_then(|mut f| writeln!(f, "{line}"))
        .map_err(|e| format!("the binding changed, its audit record was not written: {}: {e}", p.display()))
}

fn asset_text(id: &str, a: Option<&Value>) -> String {
    match a {
        Some(a) => format!("{} ({}, {})", id, dash(s(a, "name")), dash(s(a, "class"))),
        None => dash(id.to_string()),
    }
}

/// `k=v` labels as given; `k=` is a label to take away (update).
pub fn labels(given: &[String]) -> Result<Vec<(String, String)>, String> {
    given
        .iter()
        .map(|l| match l.split_once('=') {
            Some((k, v)) if !k.trim().is_empty() => Ok((k.trim().to_string(), v.trim().to_string())),
            _ => Err(format!("--label {l}: a label is k=v (env=prod)")),
        })
        .collect()
}

use crate::store::{self, dir};

/// The register as it is stored: the hosts by name (the estate's, and what
/// this node kept for itself before under other names).
pub fn read() -> Result<Vec<Host>, String> {
    let d = dir()?;
    let mut hosts = read_file(&d.join("hosts.json"))?;
    if let Some(p) = store::earlier(&d, "hosts.json") {
        for h in read_file(&p)? {
            if !hosts.iter().any(|x| x.name == h.name) {
                hosts.push(h);
            }
        }
        hosts.sort_by(|a, b| a.name.cmp(&b.name));
    }
    Ok(hosts)
}

fn read_file(p: &std::path::Path) -> Result<Vec<Host>, String> {
    match std::fs::read_to_string(p) {
        Ok(t) => {
            let v: Value = serde_json::from_str(&t).map_err(|e| format!("{}: {e}", p.display()))?;
            let mut hosts: Vec<Host> = v["hosts"].as_array().map(|a| a.iter().filter_map(Host::of_json).collect()).unwrap_or_default();
            hosts.sort_by(|a, b| a.name.cmp(&b.name));
            Ok(hosts)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!("{}: {e}", p.display())),
    }
}

/// Change the register under its lock.
fn change<T>(f: impl FnOnce(&mut Vec<Host>) -> Result<T, String>) -> Result<T, String> {
    let d = dir()?;
    std::fs::create_dir_all(&d).map_err(|e| format!("{}: {e}", d.display()))?;
    let lock = std::fs::OpenOptions::new().create(true).truncate(false).write(true).mode(0o600).open(d.join("hosts.lock")).map_err(|e| format!("the lock: {e}"))?;
    lock.lock().map_err(|e| format!("the lock: {e}"))?;
    let mut hosts = read()?;
    let out = f(&mut hosts)?;
    hosts.sort_by(|a, b| a.name.cmp(&b.name));
    let p = d.join("hosts.json");
    let text = serde_json::to_string_pretty(&json!({ "hosts": hosts.iter().map(Host::to_json).collect::<Vec<_>>() })).map_err(|e| e.to_string())?;
    // whole on the disk before it has the name
    fndn_prim::durable::atomic_write(&p, text.as_bytes(), 0o600).map_err(|e| format!("{}: {e}", p.display()))?;
    store::taken_over(&d, "hosts.json")?;
    drop(lock);
    Ok(out)
}

/// Bind connections (platforms and engines by their names) to a host: the
/// ones it does not hold yet are added; how many it holds then.
pub fn connect(name: &str, connections: &[String]) -> Result<usize, String> {
    change(|hosts| {
        let h = hosts.iter_mut().find(|h| h.name == name).ok_or_else(|| unknown(name))?;
        let before = h.connections.len();
        for c in connections {
            if !h.connections.contains(c) {
                h.connections.push(c.clone());
            }
        }
        if h.connections.len() != before {
            h.updated = now();
        }
        Ok(h.connections.len())
    })
}

pub(crate) fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// The program that runs `aoex` here.
pub fn aoex() -> Vec<String> {
    match std::env::var("AO_VIFT_AOEX") {
        Ok(v) if !v.trim().is_empty() => v.split_whitespace().map(str::to_string).collect(),
        _ => vec![fndn_prim::call::program_of("ao").display().to_string()],
    }
}

/// Ask the estate inventory: `aoex estm list <what> --output json`.
fn inventory(what: &str) -> Result<Value, String> {
    let via = aoex();
    let (prog, pre) = via.split_first().ok_or("no program")?;
    let done = fndn_prim::call::Call::program(prog).args(pre).args(["estm", "list", what, "--output", "json"]).timeout(Duration::from_secs(600)).run();
    let e = done.exit().ok_or_else(|| format!("{prog}: {done:?}"))?;
    if !e.success() {
        let why = e.stderr_text();
        return Err(why.trim().lines().last().unwrap_or("no reason given").to_string());
    }
    serde_json::from_str(e.stdout_text().trim()).map_err(|err| format!("`aoex estm list {what}`: not JSON ({err})"))
}

/// The platforms and engines the inventory lists (`aoex estm list platforms`).
pub fn platform_rows() -> Result<Vec<Value>, String> {
    Ok(rows(&inventory("platforms")?, "platforms"))
}

/// The URIs of every VM and container the inventory lists.
pub(crate) fn workload_uris() -> Result<std::collections::BTreeSet<String>, String> {
    Ok(rows(&inventory("workloads")?, "workloads").iter().filter_map(|r| r["uri"].as_str().map(str::to_string)).collect())
}

fn rows(v: &Value, key: &str) -> Vec<Value> {
    v[key].as_array().cloned().unwrap_or_default()
}

fn s(v: &Value, k: &str) -> String {
    v[k].as_str().map(str::to_string).unwrap_or_else(|| if v[k].is_null() { String::new() } else { v[k].to_string() })
}

pub(crate) fn one(m: &ArgMatches, k: &str) -> String {
    m.try_get_one::<String>(k).ok().flatten().map(|v| v.trim().to_string()).unwrap_or_default()
}

fn many(m: &ArgMatches, k: &str) -> Vec<String> {
    m.try_get_many::<String>(k).ok().flatten().into_iter().flatten().map(|v| v.trim().to_string()).filter(|v| !v.is_empty()).collect()
}

fn switch(m: &ArgMatches, k: &str) -> bool {
    m.try_get_one::<bool>(k).ok().flatten().copied().unwrap_or(false)
}

/// The host part of an address or of a platform URI: `root@kvm1.example:22`
/// → `kvm1.example`, `libvirt+ssh://admin@kvm1/system` → `kvm1`.
pub fn host_part(address: &str) -> String {
    let a = address.trim();
    let a = a.split_once("://").map_or(a, |(_, rest)| rest);
    let a = a.split(['/', '?']).next().unwrap_or("");
    let a = a.rsplit_once('@').map_or(a, |(_, h)| h);
    if let Some(v6) = a.strip_prefix('[') {
        return v6.split(']').next().unwrap_or("").to_string();
    }
    match a.rsplit_once(':') {
        Some((h, p)) if !h.contains(':') && p.chars().all(|c| c.is_ascii_digit()) => h.to_string(),
        _ => a.to_string(),
    }
}

/// The port an address names, if any.
pub fn port_part(address: &str) -> Option<u16> {
    let a = address.trim();
    let a = a.rsplit_once('@').map_or(a, |(_, h)| h);
    if let Some(v6) = a.strip_prefix('[') {
        return v6.split_once("]:").and_then(|(_, p)| p.parse().ok());
    }
    match a.rsplit_once(':') {
        Some((h, p)) if !h.contains(':') => p.parse().ok(),
        _ => None,
    }
}

/// Is a platform row of the inventory on this host: its node is the host,
/// its URI names the host or the host's address, or it is one of the
/// host's connections by name.
pub fn on_host(platform: &Value, host: &Host) -> bool {
    let node = s(platform, "node");
    let at = host_part(&s(platform, "uri"));
    let address = host_part(&host.address);
    node == host.name || (!at.is_empty() && (at == host.name || (!address.is_empty() && at == address))) || host.connections.iter().any(|c| *c == s(platform, "name"))
}

/// The host a `--host` filter names: the registered one, else a host of
/// that name alone (a node of the estate that was never registered).
fn filter_host(given: &str, hosts: &[Host]) -> Result<Option<Host>, String> {
    if given.trim().is_empty() {
        return Ok(None);
    }
    let name = host_name(given).map_err(|e| e.replace("--name", "--host"))?;
    Ok(Some(hosts.iter().find(|h| h.name == name).cloned().unwrap_or(Host { name, ..Host::default() })))
}

pub(crate) fn table(head: &[&str], body: &[Vec<String>]) -> String {
    let mut w: Vec<usize> = head.iter().map(|h| h.chars().count()).collect();
    for r in body {
        for (i, c) in r.iter().enumerate() {
            w[i] = w[i].max(c.chars().count());
        }
    }
    let line = |cells: Vec<String>| cells.iter().enumerate().map(|(i, c)| format!("{c:<width$}", width = w[i])).collect::<Vec<_>>().join("  ").trim_end().to_string();
    let mut out = vec![line(head.iter().map(|h| h.to_string()).collect())];
    out.extend(body.iter().map(|r| line(r.clone())));
    out.join("\n")
}

fn dash(v: String) -> String {
    if v.is_empty() {
        "—".into()
    } else {
        v
    }
}

/// What a host command answers: its JSON, its text, and whether it is good.
pub struct Done {
    pub json: Value,
    pub text: String,
    pub ok: bool,
}

fn good(json: Value, text: String) -> Result<Done, String> {
    Ok(Done { json, text, ok: true })
}

/// The suite's own commands of the hosts, the platforms and the inventory;
/// `None` = the path is none of them.
pub fn run(path: &str, m: &ArgMatches) -> Option<Result<Done, String>> {
    Some(match path {
        "add host" => add(m),
        "update host" => update(m),
        "remove host" => remove(m),
        "list hosts" => list(m),
        "show host" => show(m),
        "check host" => check(m),
        "onboard host" => crate::onboard::run(m),
        "apply workloads" => crate::apply::run(m),
        "list platforms" => platforms(m),
        "show platform" => platform(m),
        "inventory" => workloads(m),
        "capacity" => capacity(m),
        _ => return None,
    })
}

fn add(m: &ArgMatches) -> Result<Done, String> {
    let name = host_name(&one(m, "name"))?;
    let labels: BTreeMap<String, String> = labels(&many(m, "label"))?.into_iter().filter(|(_, v)| !v.is_empty()).collect();
    let t = now();
    let given = one(m, "asset");
    if given == "none" {
        return Err("--asset none: a new host has no binding to take away — leave --asset out".into());
    }
    let mut h = Host { name: name.clone(), address: one(m, "address"), connections: many(m, "connection"), labels, added: t, updated: t, ..Host::default() };
    let mut asset = None;
    if !given.is_empty() {
        let (id, a) = bind(&given, &name, &read()?)?;
        h.asset = id;
        asset = Some(a);
    }
    change(|hosts| {
        if !h.asset.is_empty() {
            if let Some(o) = hosts.iter().find(|x| x.asset == h.asset) {
                return Err(format!("--asset {given}: the asset {} is host:{}'s — one asset, one host under management", h.asset, o.name));
            }
        }
        if hosts.iter().any(|x| x.name == name) {
            return Err(format!("host:{name} is under management already — `aoex vift update host --name {name}` changes it"));
        }
        hosts.push(h.clone());
        Ok(())
    })?;
    if !h.asset.is_empty() {
        audit_asset("add host", &name, "", &h.asset)?;
    }
    let mut v = h.to_json();
    if let Some(a) = &asset {
        v["asset_seen"] = a.clone();
    }
    good(v, format!("host:{name} registered — address {}, {} connection(s), labels {}, asset {}", dash(h.address.clone()), h.connections.len(), h.labels_text(), asset_text(&h.asset, asset.as_ref())))
}

fn update(m: &ArgMatches) -> Result<Done, String> {
    let name = host_name(&one(m, "name"))?;
    let (address, connections, set, given) = (one(m, "address"), many(m, "connection"), labels(&many(m, "label"))?, one(m, "asset"));
    if address.is_empty() && connections.is_empty() && set.is_empty() && given.is_empty() {
        return Err("nothing to change: --address, --connection, --asset or --label".into());
    }
    let mut asset = None;
    let new_asset = match given.as_str() {
        "" => None,
        "none" => Some(String::new()),
        g => {
            let (id, a) = bind(g, &name, &read()?)?;
            asset = Some(a);
            Some(id)
        }
    };
    let mut before = String::new();
    let h = change(|hosts| {
        if let Some(id) = new_asset.as_ref().filter(|id| !id.is_empty()) {
            if let Some(o) = hosts.iter().find(|x| &x.asset == id && x.name != name) {
                return Err(format!("--asset {given}: the asset {id} is host:{}'s — one asset, one host under management", o.name));
            }
        }
        let h = hosts.iter_mut().find(|x| x.name == name).ok_or_else(|| unknown(&name))?;
        before = h.asset.clone();
        if let Some(id) = &new_asset {
            h.asset = id.clone();
        }
        if !address.is_empty() {
            h.address = address.clone();
        }
        if !connections.is_empty() {
            h.connections = connections.clone();
        }
        for (k, v) in &set {
            if v.is_empty() {
                h.labels.remove(k);
            } else {
                h.labels.insert(k.clone(), v.clone());
            }
        }
        h.updated = now();
        Ok(h.clone())
    })?;
    if before != h.asset {
        audit_asset("update host", &name, &before, &h.asset)?;
    }
    let mut v = h.to_json();
    if let Some(a) = &asset {
        v["asset_seen"] = a.clone();
    }
    good(v, format!("host:{name} changed — address {}, {} connection(s), labels {}, asset {}", dash(h.address.clone()), h.connections.len(), h.labels_text(), asset_text(&h.asset, asset.as_ref())))
}

fn unknown(name: &str) -> String {
    format!("host:{name} is not under management — `aoex vift list hosts` names the hosts")
}

fn remove(m: &ArgMatches) -> Result<Done, String> {
    let name = host_name(&one(m, "name"))?;
    let force = switch(m, "force");
    if !read()?.iter().any(|h| h.name == name) {
        return Err(unknown(&name));
    }
    // what still runs there, as the inventory lists it
    let running: Vec<String> = match inventory("workloads") {
        Ok(v) => rows(&v, "workloads").iter().filter(|r| s(r, "node") == name).map(|r| format!("{} {}", s(r, "kind"), s(r, "name"))).collect(),
        Err(why) if force => {
            eprintln!("aoex vift remove host: the inventory does not answer ({why}) — removed with --force true");
            Vec::new()
        }
        Err(why) => return Err(format!("the inventory does not answer ({why}): what runs on host:{name} is not known — `--force true` removes it all the same")),
    };
    if !running.is_empty() && !force {
        return Err(format!("host:{name} still runs {} workload(s) ({}) — drain it first (`aoex vift drain host --name {name}`), or `--force true`: the workloads stay where they run", running.len(), running.join(", ")));
    }
    let before = change(|hosts| {
        let before = hosts.iter().find(|h| h.name == name).map(|h| h.asset.clone()).unwrap_or_default();
        hosts.retain(|h| h.name != name);
        Ok(before)
    })?;
    if !before.is_empty() {
        audit_asset("remove host", &name, &before, "")?;
    }
    let tail = if running.is_empty() { String::new() } else { format!("; {} workload(s) stay where they run", running.len()) };
    good(json!({ "host": format!("host:{name}"), "removed": true, "workloads_left": running }), format!("host:{name} is out of management{tail}"))
}

fn list(m: &ArgMatches) -> Result<Done, String> {
    let want = labels(&many(m, "label"))?;
    let hosts: Vec<Host> = read()?.into_iter().filter(|h| want.iter().all(|(k, v)| h.labels.get(k).is_some_and(|x| x == v))).collect();
    let body: Vec<Vec<String>> = hosts.iter().map(|h| vec![format!("host:{}", h.name), dash(h.address.clone()), dash(h.connections.join(",")), dash(h.asset.chars().take(12).collect()), h.labels_text()]).collect();
    let text = if hosts.is_empty() { "no host under management — `aoex vift add host` registers one".to_string() } else { table(&["HOST", "ADDRESS", "CONNECTIONS", "ASSET", "LABELS"], &body) };
    good(json!({ "hosts": hosts.iter().map(Host::to_json).collect::<Vec<_>>() }), text)
}

fn platform_cells(p: &Value) -> Vec<String> {
    vec![dash(s(p, "name")), s(p, "kind"), s(p, "type"), dash(s(p, "node")), if p["connected"].as_bool().unwrap_or(false) { "yes".into() } else { "no".into() }, dash(s(p, "vms")), dash(s(p, "containers")), s(p, "uri")]
}

const PLATFORM_HEAD: &[&str] = &["PLATFORM", "KIND", "TYPE", "NODE", "CONNECTED", "VMS", "CONTAINERS", "URI"];

fn show(m: &ArgMatches) -> Result<Done, String> {
    let name = host_name(&one(m, "name"))?;
    let h = read()?.into_iter().find(|h| h.name == name).ok_or_else(|| unknown(&name))?;
    let mut v = h.to_json();
    let mut text = format!("host:{name}\n  address      {}\n  connections  {}\n  labels       {}", dash(h.address.clone()), dash(h.connections.join(", ")), h.labels_text());
    // the asset as asum has it now
    if h.asset.is_empty() {
        text.push_str("\n  asset        not bound — `aoex vift update host --asset` binds it to its asum asset");
    } else {
        match asset_of("--id", &h.asset) {
            Ok(a) => {
                let gaps = a["gaps"].as_array().map(|g| g.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")).unwrap_or_default();
                text.push_str(&format!("\n  asset        {}{}", asset_text(&h.asset, Some(&a)), if gaps.is_empty() { String::new() } else { format!(" — it lacks: {gaps}") }));
                v["asset_seen"] = a;
            }
            Err(why) => {
                text.push_str(&format!("\n  asset        {} — not read: asum does not answer for it ({why})", h.asset));
                v["asset_seen"] = Value::Null;
                v["asum"] = json!(format!("does not answer: {why}"));
            }
        }
    }
    match inventory("platforms") {
        Ok(inv) => {
            let on: Vec<Value> = rows(&inv, "platforms").into_iter().filter(|p| on_host(p, &h)).collect();
            if on.is_empty() {
                text.push_str("\n  platforms    none in the inventory");
            } else {
                text.push('\n');
                text.push_str(&table(PLATFORM_HEAD, &on.iter().map(platform_cells).collect::<Vec<_>>()));
            }
            v["platforms"] = json!(on);
        }
        Err(why) => {
            text.push_str(&format!("\n  platforms    not known: the inventory does not answer ({why})"));
            v["platforms"] = Value::Null;
            v["inventory"] = json!(format!("does not answer: {why}"));
        }
    }
    good(v, text)
}

/// The port and the seconds of `check host`: the settings, else their defaults.
pub fn check_settings(port: Option<&str>, timeout: Option<&str>) -> Result<(u16, u64), String> {
    let p = match port.map(str::trim).filter(|v| !v.is_empty()) {
        Some(v) => v.parse::<u16>().ok().filter(|p| *p > 0).ok_or_else(|| format!("the setting vift.hosts.check-port ({CHECK_PORT_ENV}={v}): a port, 1 to 65535"))?,
        None => CHECK_PORT_DEFAULT,
    };
    let t = match timeout.map(str::trim).filter(|v| !v.is_empty()) {
        Some(v) => v.parse::<u64>().ok().filter(|t| (1..=300).contains(t)).ok_or_else(|| format!("the setting vift.hosts.check-timeout ({CHECK_TIMEOUT_ENV}={v}): 1 to 300 seconds"))?,
        None => CHECK_TIMEOUT_DEFAULT,
    };
    Ok((p, t))
}

/// A setting of the group hosts: the environment, then
/// `$AO_HOME/config/vift/hosts.env` (`NAME=value` lines).
fn setting(env: &str) -> Option<String> {
    setting_of("hosts.env", env)
}

/// A setting kept in `$AO_HOME/config/vift/<file>`: the environment first.
pub fn setting_of(file: &str, env: &str) -> Option<String> {
    if let Ok(v) = std::env::var(env) {
        if !v.trim().is_empty() {
            return Some(v);
        }
    }
    let file = fndn_prim::place::Roots::now().home().join("config/vift").join(file);
    of_env_file(&std::fs::read_to_string(file).ok()?, env)
}

/// The value of `name` in the text of an env file; the last line wins.
pub fn of_env_file(text: &str, name: &str) -> Option<String> {
    fndn_prim::read::EnvMap::parse(text).given(name).map(str::to_string)
}

/// One TCP connection to the address: (answered, what was seen).
fn answers(address: &str, port: u16, secs: u64) -> (bool, String) {
    let host = host_part(address);
    let port = port_part(address).unwrap_or(port);
    let addrs = match (host.as_str(), port).to_socket_addrs() {
        Ok(a) => a.collect::<Vec<_>>(),
        Err(e) => return (false, format!("{host}: no address ({e})")),
    };
    let mut last = format!("{host}: no address");
    for a in addrs {
        match std::net::TcpStream::connect_timeout(&a, Duration::from_secs(secs)) {
            Ok(_) => return (true, format!("{a} takes a connection")),
            Err(e) => last = format!("{a}: {e}"),
        }
    }
    (false, last)
}

fn check(m: &ArgMatches) -> Result<Done, String> {
    let name = host_name(&one(m, "name"))?;
    let h = read()?.into_iter().find(|h| h.name == name).ok_or_else(|| unknown(&name))?;
    let (port, secs) = check_settings(setting(CHECK_PORT_ENV).as_deref(), setting(CHECK_TIMEOUT_ENV).as_deref())?;
    let mut checks: Vec<Value> = Vec::new();
    if h.address.is_empty() {
        checks.push(json!({ "what": "address", "ok": false, "detail": format!("host:{name} has no address — `aoex vift update host --name {name} --address …`") }));
    } else {
        let (ok, detail) = answers(&h.address, port, secs);
        checks.push(json!({ "what": format!("address {}", h.address), "ok": ok, "detail": detail }));
    }
    if !h.connections.is_empty() {
        match inventory("platforms") {
            Ok(inv) => {
                let known = rows(&inv, "platforms");
                for c in &h.connections {
                    let (ok, detail) = match known.iter().find(|p| s(p, "name") == *c || s(p, "uri") == *c) {
                        Some(p) if p["connected"].as_bool().unwrap_or(false) => (true, format!("{} — {}", s(p, "uri"), dash(s(p, "connection")))),
                        Some(p) => (false, format!("{} — not connected: {}", s(p, "uri"), dash(s(p, "connection")))),
                        None => (false, "the inventory knows no platform of this name — `aoex vift list platforms`".to_string()),
                    };
                    checks.push(json!({ "what": format!("connection {c}"), "ok": ok, "detail": detail }));
                }
            }
            Err(why) => {
                for c in &h.connections {
                    checks.push(json!({ "what": format!("connection {c}"), "ok": false, "detail": format!("the inventory does not answer ({why})") }));
                }
            }
        }
    }
    let ok = checks.iter().all(|c| c["ok"].as_bool().unwrap_or(false));
    let body: Vec<Vec<String>> = checks.iter().map(|c| vec![s(c, "what"), if c["ok"].as_bool().unwrap_or(false) { "ok".into() } else { "FAILED".into() }, s(c, "detail")]).collect();
    let text = format!("host:{name} — {}\n{}", if ok { "answers on its address and every connection" } else { "does not answer everywhere" }, table(&["CHECK", "RESULT", "DETAIL"], &body));
    Ok(Done { json: json!({ "host": format!("host:{name}"), "ok": ok, "checks": checks }), text, ok })
}

fn platforms(m: &ArgMatches) -> Result<Done, String> {
    let host = filter_host(&one(m, "host"), &read()?)?;
    let inv = inventory("platforms").map_err(|why| format!("the inventory does not answer ({why})"))?;
    let found: Vec<Value> = rows(&inv, "platforms").into_iter().filter(|p| host.as_ref().is_none_or(|h| on_host(p, h))).collect();
    let text = if found.is_empty() { "no platform or engine in the inventory — the members register them (`aoex vift vvft add platform`, `aoex vift vcft add platform`)".to_string() } else { table(PLATFORM_HEAD, &found.iter().map(platform_cells).collect::<Vec<_>>()) };
    good(json!({ "platforms": found }), text)
}

fn platform(m: &ArgMatches) -> Result<Done, String> {
    let target = one(m, "platform");
    let inv = inventory("platforms").map_err(|why| format!("the inventory does not answer ({why})"))?;
    let p = rows(&inv, "platforms").into_iter().find(|p| s(p, "uri") == target || s(p, "name") == target).ok_or_else(|| format!("--platform {target}: no platform or engine of this URI or name in the inventory — `aoex vift list platforms` names them"))?;
    let hosts = read()?;
    let host = hosts.iter().find(|h| on_host(&p, h)).map(|h| format!("host:{}", h.name)).unwrap_or_default();
    let member = if s(&p, "kind") == "vm" { "vvft" } else { "vcft" };
    let text = format!(
        "{}\n  uri         {}\n  kind        {} ({})\n  member      {member}\n  node        {}\n  host        {}\n  connected   {} — {}\n  holds       {} VM(s), {} container(s)",
        dash(s(&p, "name")),
        s(&p, "uri"),
        s(&p, "kind"),
        dash(s(&p, "type")),
        dash(s(&p, "node")),
        dash(host.clone()),
        if p["connected"].as_bool().unwrap_or(false) { "yes" } else { "no" },
        dash(s(&p, "connection")),
        dash(s(&p, "vms")),
        dash(s(&p, "containers"))
    );
    let mut v = p.clone();
    v["member"] = json!(member);
    v["host"] = json!(host);
    good(v, text)
}

/// WHOSE A WORKLOAD IS — its owner field first, its class only where the
/// row names no owner: (`ao` | `customer`, the owner shown, what said it).
///
/// - the label `ao.owner=<family>` (what AO's families write on their own
///   workloads): AO's, owner `ao:<family>`;
/// - the row's `owner` (a lab's, a label's, or what `aoex estm set owner`
///   wrote): `ao` or `ao:<family>` is AO's, every other owner a customer's
///   — whatever the class says;
/// - no owner on the row: the class decides (infra, service = AO's), and
///   the owner shown is `ao` then.
pub fn owned_by(r: &Value) -> (&'static str, String, &'static str) {
    if let Some(f) = r["labels"]["ao.owner"].as_str().map(str::trim).filter(|f| !f.is_empty()) {
        return ("ao", format!("ao:{f}"), "label");
    }
    let owner = s(r, "owner").trim().to_string();
    if !owner.is_empty() {
        let ao = owner.eq_ignore_ascii_case("ao") || owner.to_ascii_lowercase().starts_with("ao:");
        return (if ao { "ao" } else { "customer" }, owner, "owner");
    }
    if matches!(r["class"].as_str().unwrap_or(""), "infra" | "service") {
        ("ao", "ao".into(), "class")
    } else {
        ("customer", String::new(), "class")
    }
}

/// Does a workload row pass the inventory's filters.
pub fn passes(r: &Value, host: Option<&str>, labels: &[(String, String)], kind: &str, state: &str, owner: &str) -> Result<bool, String> {
    let ao = owned_by(r).0 == "ao";
    let by_owner = match owner {
        "" => true,
        "ao" => ao,
        "customer" => !ao,
        other => return Err(format!("--owner {other}: customer or ao")),
    };
    let by_kind = kind.is_empty() || s(r, "kind") == kind || s(r, "engine") == kind || s(r, "type") == kind || (kind == "container" && s(r, "kind") != "vm");
    Ok(by_owner && by_kind && host.is_none_or(|h| s(r, "node") == h) && (state.is_empty() || s(r, "state") == state) && labels.iter().all(|(k, v)| r["labels"][k].as_str() == Some(v.as_str())))
}

fn workloads(m: &ArgMatches) -> Result<Done, String> {
    let host = filter_host(&one(m, "host"), &read()?)?.map(|h| h.name);
    let (want, kind, state, owner) = (labels(&many(m, "label"))?, one(m, "kind"), one(m, "state"), one(m, "owner"));
    let inv = inventory("workloads").map_err(|why| format!("the inventory does not answer ({why})"))?;
    let mut found = Vec::new();
    for mut r in rows(&inv, "workloads") {
        if passes(&r, host.as_deref(), &want, &kind, &state, &owner)? {
            // the owner field of the listing: whose it is, and what said so
            let (whose, shown, by) = owned_by(&r);
            r["owned_by"] = json!(whose);
            r["owner_shown"] = json!(shown);
            r["owner_from"] = json!(by);
            found.push(r);
        }
    }
    let body: Vec<Vec<String>> = found.iter().map(|r| vec![s(r, "kind"), s(r, "name"), dash(s(r, "state")), dash(s(r, "node")), dash(s(r, "platform_name")), dash(s(r, "class")), dash(s(r, "owner_shown")), s(r, "owned_by")]).collect();
    let text = if found.is_empty() { "no VM or container passes the filters".to_string() } else { table(&["KIND", "NAME", "STATE", "HOST", "PLATFORM", "CLASS", "OWNER", "WHOSE"], &body) };
    let ao = found.iter().filter(|r| r["owned_by"] == "ao").count();
    good(json!({ "workloads": found, "owners": { "ao": ao, "customer": found.len() - ao }, "not_collected": inv["not_collected"] }), text)
}

/// Is a capacity row of the inventory this host's: an own node of that
/// name, or a host a platform reaches over its API (`where: platform`) —
/// by its name, or by the host or the address its URI names.
pub fn capacity_on(row: &Value, host: &Host) -> bool {
    if s(row, "node") == host.name {
        return true;
    }
    // `proxmox://pve9:8006/pve9`: the manager's address, then the host's own name
    let uri = s(row, "host");
    let (at, leaf) = (host_part(&uri), uri.rsplit('/').next().unwrap_or("").to_string());
    let address = host_part(&host.address);
    let names = |x: &str| !x.is_empty() && (x == host.name || (!address.is_empty() && x == address));
    let single = uri.split_once("://").is_some_and(|(_, rest)| !rest.trim_end_matches('/').contains('/'));
    names(&leaf) || (single && names(&at))
}

/// Bytes for a person: `7.5 GiB`.
fn size(v: &Value) -> String {
    let b = v.as_u64().unwrap_or(0) as f64;
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut i = 0;
    let mut x = b;
    while x >= 1024.0 && i + 1 < UNITS.len() {
        x /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{b:.0} B")
    } else {
        format!("{x:.1} {}", UNITS[i])
    }
}

/// `capacity`: what every host has and what is free, VMs and containers
/// together — the estate's own nodes as their collection measured them, and
/// the hosts of the platforms a member reaches only over its API (Proxmox
/// VE, vSphere, Nutanix …) as the platform says them: nothing is measured
/// there, free is what the running VMs are not given.
fn capacity(m: &ArgMatches) -> Result<Done, String> {
    let host = filter_host(&one(m, "host"), &read()?)?;
    let mut inv = inventory("capacity").map_err(|why| format!("the inventory does not answer ({why})"))?;
    let found: Vec<Value> = rows(&inv, "nodes").into_iter().filter(|r| host.as_ref().is_none_or(|h| capacity_on(r, h))).collect();
    let api = found.iter().filter(|r| r["measured"] == false).count();
    let body: Vec<Vec<String>> = found
        .iter()
        .map(|r| {
            let platform = r["measured"] == false;
            let disks = r["storage"].as_array().into_iter().flatten().map(|d| format!("{} {} of {}", s(d, "name"), size(&d["free"]), size(&d["size"]))).collect::<Vec<_>>().join(", ");
            vec![
                format!("host:{}{}", s(r, "node"), if platform { " *" } else { "" }),
                if platform { dash(s(r, "platform")) } else { "node".into() },
                s(r, "cpus"),
                s(r, "cpus_free"),
                s(r, "cpus_vms"),
                size(&r["memory"]),
                size(&r["memory_free"]),
                size(&r["memory_vms"]),
                dash(s(r, "vms")),
                dash(s(r, "containers")),
                dash(disks),
            ]
        })
        .collect();
    let mut text = if found.is_empty() {
        match &host {
            Some(h) => format!("no capacity of host:{} in the inventory — an own node says it with its collection (`aoex estm collect node`), a host reached over its platform's API with the hypervisor collector (the setting estm.collect.hypervisors)", h.name),
            None => "no capacity in the inventory — `aoex estm collect node` reads a node".to_string(),
        }
    } else {
        table(&["HOST", "WHERE", "CPUS", "FREE", "GIVEN TO VMS", "MEMORY", "FREE", "GIVEN TO VMS", "VMS", "CONTAINERS", "STORAGE FREE"], &body)
    };
    if api > 0 {
        text.push_str("\n* reached only over its platform's API: what it has as the platform says it, free = what its running VMs are not given; nothing is measured there");
    }
    if let Some(o) = inv.as_object_mut() {
        o.insert("nodes".into(), json!(found));
        o.insert("over_api".into(), json!(api));
    }
    good(inv, text)
}

#[cfg(test)]
mod tests {
    use super::*;

    // tests: capacity
    #[test]
    fn a_capacity_row_is_a_hosts_by_its_node_or_by_the_host_its_platform_names() {
        let own = json!({ "node": "ao01", "where": "node", "measured": true });
        let api = json!({ "node": "pve9", "host": "proxmox://pve-mgr.example:8006/pve9", "platform": "proxmox://pve-mgr.example:8006", "where": "platform", "measured": false });
        let alone = json!({ "node": "esx7", "host": "vsphere://esx7.example", "platform": "vsphere://esx7.example", "where": "platform", "measured": false });
        let h = |name: &str, address: &str| Host { name: name.into(), address: address.into(), ..Host::default() };
        assert!(capacity_on(&own, &h("ao01", "")) && !capacity_on(&own, &h("ao02", "")));
        assert!(capacity_on(&api, &h("pve9", "")), "by its name");
        assert!(capacity_on(&api, &h("rack7-u3", "root@pve9:22")), "registered under another name: by its address");
        assert!(!capacity_on(&api, &h("pve-mgr.example", "")), "the manager's address is not the host");
        assert!(capacity_on(&alone, &h("hv7", "esx7.example")), "a platform of one host: the address its URI names");
        assert!(!capacity_on(&api, &h("pve8", "pve8.example")));
        assert_eq!((size(&json!(0)), size(&json!(8589934592u64)), size(&json!(1536))), ("0 B".to_string(), "8.0 GiB".to_string(), "1.5 KiB".to_string()));
    }

    // tests: add host, update host, list hosts
    #[test]
    fn a_name_is_the_same_with_and_without_its_prefix_and_labels_are_k_v() {
        assert_eq!(host_name("host:kvm1").as_deref(), Ok("kvm1"));
        assert_eq!(host_name(" kvm1.example ").as_deref(), Ok("kvm1.example"));
        assert!(host_name("").is_err() && host_name("host:").is_err() && host_name("kvm 1").is_err() && host_name("a/b").is_err());
        assert_eq!(labels(&["env=prod".into(), "site=".into()]), Ok(vec![("env".into(), "prod".into()), ("site".into(), String::new())]));
        assert!(labels(&["prod".into()]).is_err() && labels(&["=x".into()]).is_err());
    }

    // tests: check host, show platform
    // tests: add host, update host
    #[test]
    fn an_asset_is_named_by_its_id_code_or_serial() {
        assert_eq!(asset_ref("id:0A1b2c3d"), Ok(("--id", "0a1b2c3d".to_string())));
        assert_eq!(asset_ref("code:dc:FRA1-R07-U12"), Ok(("--code", "dc:FRA1-R07-U12".to_string())));
        assert_eq!(asset_ref("serial:Supermicro:S12345"), Ok(("--serial", "Supermicro:S12345".to_string())));
        for bad in ["kvm1", "id:xyz1", "id:ab", "code:dc", "code::x", "serial:maker:", "name:kvm1"] {
            assert!(asset_ref(bad).is_err(), "{bad}");
        }
        let h = Host { name: "kvm1".into(), asset: "abcd".into(), ..Host::default() };
        assert_eq!(h.to_json()["asset"], json!("abcd"));
        assert_eq!(Host::of_json(&h.to_json()).map(|h| h.asset).as_deref(), Some("abcd"));
        assert_eq!(Host::default().to_json()["asset"], Value::Null);
    }

    #[test]
    fn the_host_and_the_port_of_an_address_and_of_a_uri() {
        assert_eq!(host_part("root@kvm1.example:2222"), "kvm1.example");
        assert_eq!(port_part("root@kvm1.example:2222"), Some(2222));
        assert_eq!((host_part("kvm1").as_str(), port_part("kvm1")), ("kvm1", None));
        assert_eq!(host_part("libvirt+ssh://admin@kvm1/system"), "kvm1");
        assert_eq!(host_part("podman:///user"), "");
        assert_eq!((host_part("[2001:db8::1]:22").as_str(), port_part("[2001:db8::1]:22")), ("2001:db8::1", Some(22)));
        assert_eq!((host_part("2001:db8::1").as_str(), port_part("2001:db8::1")), ("2001:db8::1", None));
    }

    // tests: list platforms, show host
    #[test]
    fn a_platform_is_on_a_host_by_its_node_its_uri_or_a_connection() {
        let h = Host { name: "kvm1".into(), address: "root@kvm1.example".into(), connections: vec!["kvm1-podman".into()], ..Host::default() };
        assert!(on_host(&json!({ "node": "kvm1", "uri": "qemu:///system" }), &h));
        assert!(on_host(&json!({ "node": "", "uri": "libvirt+ssh://kvm1/system" }), &h));
        assert!(on_host(&json!({ "node": "", "uri": "proxmox://kvm1.example:8006" }), &h));
        assert!(on_host(&json!({ "node": "", "uri": "podman:///user", "name": "kvm1-podman" }), &h));
        assert!(!on_host(&json!({ "node": "kvm2", "uri": "libvirt+ssh://kvm2/system", "name": "kvm2-libvirt" }), &h));
        assert!(!on_host(&json!({ "node": "", "uri": "podman:///user", "name": "other" }), &h));
    }

    // tests: inventory
    #[test]
    fn the_inventory_filters_by_host_label_kind_state_and_owner() {
        let vm = json!({ "kind": "vm", "name": "web1", "state": "running", "node": "kvm1", "class": "lab", "labels": { "env": "prod" } });
        let ct = json!({ "kind": "container", "name": "ceph-mon", "state": "running", "node": "kvm1", "class": "infra", "engine": "oci", "labels": {} });
        let all = |r: &Value| passes(r, None, &[], "", "", "").unwrap();
        assert!(all(&vm) && all(&ct));
        assert!(passes(&vm, Some("kvm1"), &[("env".into(), "prod".into())], "vm", "running", "customer").unwrap());
        assert!(!passes(&vm, Some("kvm2"), &[], "", "", "").unwrap());
        assert!(!passes(&vm, None, &[("env".into(), "test".into())], "", "", "").unwrap());
        assert!(!passes(&vm, None, &[], "oci", "", "").unwrap() && passes(&ct, None, &[], "oci", "", "").unwrap() && passes(&ct, None, &[], "container", "", "").unwrap());
        assert!(!passes(&vm, None, &[], "", "stopped", "").unwrap());
        assert!(passes(&ct, None, &[], "", "", "ao").unwrap() && !passes(&ct, None, &[], "", "", "customer").unwrap() && !passes(&vm, None, &[], "", "", "ao").unwrap());
        assert!(passes(&vm, None, &[], "", "", "nobody").is_err());
    }

    // tests: inventory
    #[test]
    fn a_workload_is_aos_by_its_owner_field_and_by_its_class_only_without_one() {
        let row = |owner: &str, class: &str, family: &str| json!({ "kind": "vm", "name": "x", "owner": owner, "class": class, "labels": if family.is_empty() { json!({}) } else { json!({ "ao.owner": family }) } });
        // the owner field: `ao` (as `aoex estm set owner --owner ao` writes it) is AO's, whatever the class
        assert_eq!(owned_by(&row("ao", "lab", "")), ("ao", "ao".to_string(), "owner"));
        assert_eq!(owned_by(&row("AO:prot", "", "")), ("ao", "AO:prot".to_string(), "owner"));
        // a customer's owner on a row of an AO class: the owner field wins
        assert_eq!(owned_by(&row("ada", "service", "")), ("customer", "ada".to_string(), "owner"));
        // the label AO's families write on their own workloads
        assert_eq!(owned_by(&row("ada", "lab", "prot")), ("ao", "ao:prot".to_string(), "label"));
        // no owner: the class says it, and the owner shown is ao
        assert_eq!(owned_by(&row("", "infra", "")), ("ao", "ao".to_string(), "class"));
        assert_eq!(owned_by(&row("", "lab", "")), ("customer", String::new(), "class"));
        assert_eq!(owned_by(&json!({ "kind": "vm" })), ("customer", String::new(), "class"));
        // an account whose name only begins like it is no AO owner
        assert_eq!(owned_by(&row("aoife", "", "")).0, "customer");
        // the filter follows the field
        let p = |r: &Value, o: &str| passes(r, None, &[], "", "", o).unwrap();
        assert!(p(&row("ao", "lab", ""), "ao") && !p(&row("ao", "lab", ""), "customer"));
        assert!(p(&row("ada", "service", ""), "customer") && !p(&row("ada", "service", ""), "ao"));
    }

    // tests: check host
    #[test]
    fn check_host_reads_its_port_and_its_seconds_from_the_settings() {
        assert_eq!(check_settings(None, None), Ok((CHECK_PORT_DEFAULT, CHECK_TIMEOUT_DEFAULT)));
        assert_eq!(check_settings(Some(" 2222 "), Some("9")), Ok((2222, 9)));
        assert!(check_settings(Some("0"), None).is_err() && check_settings(Some("ssh"), None).is_err());
        assert!(check_settings(None, Some("0")).is_err() && check_settings(None, Some("301")).is_err());
    }

    // tests: check host
    #[test]
    fn a_setting_is_read_from_the_lines_of_its_env_file() {
        let t = "# hosts\nAO_VIFT_HOSTS_CHECK_PORT=2222\nexport AO_VIFT_HOSTS_CHECK_TIMEOUT=\"9\"\nAO_VIFT_HOSTS_CHECK_PORT=5986\n";
        assert_eq!(of_env_file(t, CHECK_PORT_ENV).as_deref(), Some("5986"));
        assert_eq!(of_env_file(t, CHECK_TIMEOUT_ENV).as_deref(), Some("9"));
        assert_eq!(of_env_file(t, "AO_OTHER"), None);
    }

    // tests: check host
    #[test]
    fn a_listener_answers_and_a_closed_port_does_not() {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let (ok, seen) = answers(&format!("127.0.0.1:{port}"), 1, 2);
        assert!(ok, "{seen}");
        drop(l);
        // a port just closed may be taken by another process of the host at once: one of a few fresh closed ports must refuse
        let refused = std::iter::once(port).chain((0..4).map(|_| std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port())).any(|p| !answers(&format!("127.0.0.1:{p}"), 1, 2).0);
        assert!(refused);
    }

    #[test]
    fn a_host_is_read_back_as_it_was_written() {
        let h = Host { name: "kvm1".into(), address: "kvm1.example".into(), connections: vec!["a".into(), "b".into()], labels: [("env".to_string(), "prod".to_string())].into(), asset: String::new(), added: 5, updated: 7 };
        assert_eq!(Host::of_json(&h.to_json()), Some(h.clone()));
        assert_eq!(h.to_json()["host"], "host:kvm1");
        assert_eq!(table(&["A", "BB"], &[vec!["xxx".into(), "y".into()]]), "A    BB\nxxx  y");
    }
}
