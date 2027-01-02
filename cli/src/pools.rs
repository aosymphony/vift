//! RESOURCE POOLS — an organisation's share of the estate: how many vCPUs,
//! how much memory and storage, how many VMs and containers its workloads
//! may have together, over every platform and engine. A pool may lie in
//! another (`--parent`): what it holds counts in every pool above it.
//!
//! A SHARE is what one workload takes of a pool. It is reserved before the
//! workload is made (`reserve share`), confirmed when it is there (`confirm
//! share`) and given back when it is deleted or was not made (`release
//! share`). The members do that for every VM and container whose label
//! names a pool (`create vm --label pool=<name>`, `create container --label
//! pool=<name>`).
//!
//! TWO REQUESTS AT THE SAME MOMENT NEVER EXCEED A POOL: a reservation is read,
//! judged and written under the one lock of `pools.json` in the estate
//! store — for every node of the estate. Who comes second sees the first
//! one's share and is refused by name.
//!
//! A reservation never ends by itself: a create whose host was lost in the
//! middle leaves its share reserved, so the pool is never exceeded by what
//! may still come up. `check pools` names what is reserved for longer than
//! `vift.pools.reservation` and what the inventory does not list.
//!
//! A TENANT NEITHER SEES NOR USES ANOTHER'S SHARE: an account sees and uses
//! the pools of its own organisation; a pool of another is answered as a
//! pool that is not there. The estate's accounts
//! (`vift.pools.estate-accounts`) see and use every pool.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use clap::ArgMatches;
use serde_json::{json, Value};

use crate::hosts::{self, Done};

/// What is counted, in this order.
pub const DIMS: [(&str, &str); 5] = [("cpus", "vCPUs"), ("memory_mib", "MiB memory"), ("storage_bytes", "bytes storage"), ("vms", "VMs"), ("containers", "containers")];

/// Amounts by dimension (a limit that is not there is not set).
pub type Amounts = BTreeMap<String, u64>;

/// What one workload takes.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Share {
    /// vm · container
    pub kind: String,
    pub cpus: u64,
    pub memory_mib: u64,
    pub storage_bytes: u64,
    /// reserved (asked before it is made) · held (it is there)
    pub state: String,
    pub by: String,
    pub at: u64,
}

impl Share {
    fn amounts(&self) -> Amounts {
        let mut a = Amounts::new();
        a.insert("cpus".into(), self.cpus);
        a.insert("memory_mib".into(), self.memory_mib);
        a.insert("storage_bytes".into(), self.storage_bytes);
        a.insert(if self.kind == "container" { "containers" } else { "vms" }.into(), 1);
        a
    }
    fn to_json(&self, workload: &str) -> Value {
        json!({ "workload": workload, "kind": self.kind, "cpus": self.cpus, "memory_mib": self.memory_mib, "storage_bytes": self.storage_bytes, "state": self.state, "by": self.by, "at": self.at })
    }
    fn of_json(v: &Value) -> Option<(String, Share)> {
        let n = |k: &str| v[k].as_u64().unwrap_or(0);
        let t = |k: &str| v[k].as_str().unwrap_or("").to_string();
        Some((v["workload"].as_str()?.to_string(), Share { kind: t("kind"), cpus: n("cpus"), memory_mib: n("memory_mib"), storage_bytes: n("storage_bytes"), state: t("state"), by: t("by"), at: n("at") }))
    }
}

/// A pool.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Pool {
    pub name: String,
    pub organisation: String,
    /// the pool it lies in (empty: none)
    pub parent: String,
    pub limits: Amounts,
    /// by the workload's URI
    pub shares: BTreeMap<String, Share>,
    pub made: u64,
}

impl Pool {
    fn to_json(&self) -> Value {
        json!({ "name": self.name, "organisation": self.organisation, "parent": self.parent, "limits": self.limits, "made": self.made, "shares": self.shares.iter().map(|(w, s)| s.to_json(w)).collect::<Vec<_>>() })
    }
    fn of_json(v: &Value) -> Option<Pool> {
        let t = |k: &str| v[k].as_str().unwrap_or("").to_string();
        let limits = v["limits"].as_object().map(|o| o.iter().filter_map(|(k, x)| Some((k.clone(), x.as_u64()?))).collect()).unwrap_or_default();
        let shares = v["shares"].as_array().map(|a| a.iter().filter_map(Share::of_json).collect()).unwrap_or_default();
        Some(Pool { name: v["name"].as_str()?.to_string(), organisation: t("organisation"), parent: t("parent"), limits, shares, made: v["made"].as_u64().unwrap_or(0) })
    }
}

/// Who asks.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Who {
    pub account: String,
    /// empty: an individual
    pub organisation: String,
    /// one of the estate's accounts: every pool
    pub estate: bool,
}

impl Who {
    pub fn sees(&self, p: &Pool) -> bool {
        self.estate || (!self.organisation.is_empty() && p.organisation == self.organisation)
    }
    fn whose(&self) -> String {
        if self.organisation.is_empty() {
            format!("the account {}", self.account)
        } else {
            format!("the organisation {}", self.organisation)
        }
    }
}

/// A pool that is not there — and one the caller may not see: the same words.
fn unknown(name: &str) -> String {
    format!("no pool {name} — `aoex vift list pools` names the pools")
}

fn find<'a>(pools: &'a [Pool], who: &Who, name: &str) -> Result<&'a Pool, String> {
    pools.iter().find(|p| p.name == name && who.sees(p)).ok_or_else(|| unknown(name))
}

/// What a pool holds: its own shares and those of every pool in it.
pub fn held(pools: &[Pool], name: &str) -> Amounts {
    let mut a = Amounts::new();
    let mut seen = BTreeSet::new();
    let mut todo = vec![name.to_string()];
    while let Some(n) = todo.pop() {
        if !seen.insert(n.clone()) {
            continue;
        }
        for p in pools.iter().filter(|p| p.name == n) {
            for s in p.shares.values() {
                for (k, v) in s.amounts() {
                    *a.entry(k).or_default() += v;
                }
            }
        }
        todo.extend(pools.iter().filter(|p| p.parent == n).map(|p| p.name.clone()));
    }
    a
}

/// The pool and every pool above it, the nearest first.
fn chain(pools: &[Pool], name: &str) -> Vec<String> {
    let (mut out, mut n) = (Vec::new(), name.to_string());
    while !n.is_empty() && !out.contains(&n) {
        out.push(n.clone());
        n = pools.iter().find(|p| p.name == n).map(|p| p.parent.clone()).unwrap_or_default();
    }
    out
}

/// What of `has` lies above the pool's limits, in words; empty = within.
fn above(p: &Pool, has: &Amounts) -> Vec<String> {
    DIMS.iter().filter_map(|(k, word)| p.limits.get(*k).filter(|l| has.get(*k).copied().unwrap_or(0) > **l).map(|l| format!("{} {word} of {l}", has.get(*k).copied().unwrap_or(0)))).collect()
}

/// A SHARE IS RESERVED — or refused, and then nothing is changed. A
/// workload that has a share of this pool already changes it (an update to
/// another size); one with a share of another pool is refused. Every pool
/// above is asked too.
pub fn reserve(pools: &mut [Pool], who: &Who, pool: &str, workload: &str, share: Share) -> Result<(), String> {
    find(pools, who, pool)?;
    if let Some(o) = pools.iter().find(|p| p.name != pool && p.shares.contains_key(workload)) {
        // a pool the caller may not see is not named
        return Err(if who.sees(o) { format!("{workload} has a share of the pool {}: `aoex vift release share --workload {workload}` gives it back first", o.name) } else { format!("{workload} has a share of another pool") });
    }
    let i = pools.iter().position(|p| p.name == pool).ok_or_else(|| unknown(pool))?;
    let before = pools[i].shares.insert(workload.to_string(), share.clone());
    let mut over = Vec::new();
    for n in chain(pools, pool) {
        if let Some(p) = pools.iter().find(|p| p.name == n) {
            let a = above(p, &held(pools, &n));
            if !a.is_empty() {
                over.push(format!("the pool {n} would hold {}", a.join(", ")));
            }
        }
    }
    if over.is_empty() {
        if let (Some(b), Some(s)) = (before, pools[i].shares.get_mut(workload)) {
            // an update keeps what it was: a held share stays held
            s.state = b.state;
        }
        return Ok(());
    }
    match before {
        Some(b) => pools[i].shares.insert(workload.to_string(), b),
        None => pools[i].shares.remove(workload),
    };
    Err(format!("{}: {workload} gets no share", over.join("; ")))
}

fn share_mut<'a>(pools: &'a mut [Pool], who: &Who, workload: &str) -> Option<&'a mut Pool> {
    pools.iter_mut().find(|p| who.sees(p) && p.shares.contains_key(workload))
}

/// The workload is there: its share is held. The pool's name.
pub fn confirm(pools: &mut [Pool], who: &Who, workload: &str) -> Result<String, String> {
    let p = share_mut(pools, who, workload).ok_or_else(|| format!("{workload} has no share of a pool"))?;
    if let Some(s) = p.shares.get_mut(workload) {
        s.state = "held".into();
    }
    Ok(p.name.clone())
}

/// The share is given back. The pool's name; `None` = it had none.
pub fn release(pools: &mut [Pool], who: &Who, workload: &str) -> Option<String> {
    let p = share_mut(pools, who, workload)?;
    p.shares.remove(workload);
    Some(p.name.clone())
}

// ── the record ─────────────────────────────────────────────────────────

fn read_at(d: &Path) -> Result<Vec<Pool>, String> {
    let p = d.join("pools.json");
    match std::fs::read_to_string(&p) {
        Ok(t) => {
            let v: Value = serde_json::from_str(&t).map_err(|e| format!("{}: {e}", p.display()))?;
            Ok(v["pools"].as_array().map(|a| a.iter().filter_map(Pool::of_json).collect()).unwrap_or_default())
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!("{}: {e}", p.display())),
    }
}

/// ONE CHANGE OF THE POOLS, read and written under their lock; what `f`
/// refuses is not written.
pub fn change_at<T>(d: &Path, f: impl FnOnce(&mut Vec<Pool>) -> Result<T, String>) -> Result<T, String> {
    std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    let p = d.join("pools.json");
    let lock = fndn_prim::durable::StoreLock::exclusive(&p).map_err(|e| format!("the lock of {}: {e}", p.display()))?;
    let mut pools = read_at(d)?;
    let before = pools.clone();
    let out = f(&mut pools)?;
    if pools != before {
        pools.sort_by(|a, b| a.name.cmp(&b.name));
        let text = serde_json::to_string_pretty(&json!({ "pools": pools.iter().map(Pool::to_json).collect::<Vec<_>>() })).map_err(|e| e.to_string())?;
        fndn_prim::durable::atomic_write(&p, text.as_bytes(), 0o600).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    drop(lock);
    Ok(out)
}

fn change<T>(f: impl FnOnce(&mut Vec<Pool>) -> Result<T, String>) -> Result<T, String> {
    change_at(&crate::store::dir()?, f)
}

fn read() -> Result<Vec<Pool>, String> {
    read_at(&crate::store::dir()?)
}

// ── who asks ───────────────────────────────────────────────────────────

fn setting(env: &str) -> Option<String> {
    hosts::setting_of("pools.env", env)
}

/// The organisation of an account: the file `vift.pools.organisations`
/// names (`account=organisation` lines) where it is set, else usrm's.
fn organisation_of(account: &str) -> String {
    match setting("AO_VIFT_POOLS_ORGANISATIONS") {
        Some(f) => std::fs::read_to_string(f.trim()).ok().and_then(|t| hosts::of_env_file(&t, account)).unwrap_or_default().trim().to_string(),
        None => estm_lib::scope::usrm_org(account),
    }
}

pub fn who() -> Who {
    let account = hosts::caller();
    let estate = setting("AO_VIFT_POOLS_ESTATE_ACCOUNTS").unwrap_or_else(|| "aoadm,root".into()).split(',').any(|a| a.trim() == account);
    let organisation = if estate { String::new() } else { organisation_of(&account) };
    Who { account, organisation, estate }
}

// ── the commands ───────────────────────────────────────────────────────

/// A size with its unit (64GiB, 512MiB, 2TiB; a bare number is bytes).
pub fn size(text: &str) -> Result<u64, String> {
    let t = text.trim();
    let at = t.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(t.len());
    let n: f64 = t[..at].parse().map_err(|_| format!("{text}: a size with its unit (64GiB, 512MiB)"))?;
    let f: f64 = match t[at..].trim().to_ascii_lowercase().as_str() {
        "" | "b" => 1.0,
        "k" | "kib" => 1024.0,
        "m" | "mib" => 1024.0 * 1024.0,
        "g" | "gib" => 1024.0 * 1024.0 * 1024.0,
        "t" | "tib" => 1024.0 * 1024.0 * 1024.0 * 1024.0,
        u => return Err(format!("{text}: the unit {u} is none of KiB, MiB, GiB, TiB")),
    };
    Ok((n * f) as u64)
}

fn count(m: &ArgMatches, k: &str) -> Result<u64, String> {
    let v = hosts::one(m, k);
    if v.is_empty() {
        return Ok(0);
    }
    v.parse().map_err(|_| format!("--{k} {v}: a whole number"))
}

/// The limits a call names: `none` takes one away.
fn limits_of(m: &ArgMatches) -> Result<Vec<(&'static str, Option<u64>)>, String> {
    let mut out = Vec::new();
    for (flag, dim) in [("cpus", "cpus"), ("memory", "memory_mib"), ("storage", "storage_bytes"), ("vms", "vms"), ("containers", "containers")] {
        let v = hosts::one(m, flag);
        if v.is_empty() {
            continue;
        }
        out.push((
            dim,
            match (v.as_str(), flag) {
                ("none", _) => None,
                (_, "memory") => Some(size(&v)? >> 20),
                (_, "storage") => Some(size(&v)?),
                _ => Some(v.parse().map_err(|_| format!("--{flag} {v}: a whole number, or none"))?),
            },
        ));
    }
    Ok(out)
}

fn limit_text(p: &Pool, has: &Amounts) -> String {
    let parts: Vec<String> = DIMS.iter().filter(|(k, _)| p.limits.contains_key(*k) || has.get(*k).copied().unwrap_or(0) > 0).map(|(k, word)| format!("{} of {} {word}", has.get(*k).copied().unwrap_or(0), p.limits.get(*k).map_or("any".to_string(), u64::to_string))).collect();
    if parts.is_empty() {
        "nothing held, no limit".into()
    } else {
        parts.join(", ")
    }
}

fn pool_json(pools: &[Pool], p: &Pool) -> Value {
    let has = held(pools, &p.name);
    let free: Amounts = p.limits.iter().map(|(k, l)| (k.clone(), l.saturating_sub(has.get(k).copied().unwrap_or(0)))).collect();
    let mut v = p.to_json();
    v["held"] = json!(has);
    v["free"] = json!(free);
    v["pools"] = json!(pools.iter().filter(|c| c.parent == p.name).map(|c| c.name.clone()).collect::<Vec<_>>());
    v
}

fn name_of(m: &ArgMatches, k: &str) -> Result<String, String> {
    let n = hosts::one(m, k);
    if n.is_empty() || !n.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')) {
        return Err(format!("--{k} {n}: a pool's name — letters, digits, - _ ."));
    }
    Ok(n)
}

fn create(m: &ArgMatches) -> Result<Done, String> {
    let (name, organisation, parent) = (name_of(m, "name")?, hosts::one(m, "organisation"), hosts::one(m, "parent"));
    if organisation.is_empty() {
        return Err("--organisation: whose pool it is".into());
    }
    let limits: Amounts = limits_of(m)?.into_iter().filter_map(|(k, v)| Some((k.to_string(), v?))).collect();
    let w = who();
    let p = Pool { name: name.clone(), organisation: organisation.clone(), parent: parent.clone(), limits, shares: BTreeMap::new(), made: hosts::now() };
    let q = p.clone();
    change(move |pools| {
        if !w.estate && w.organisation != organisation {
            return Err(format!("{} makes pools of its own only: --organisation {}", w.whose(), w.organisation));
        }
        if pools.iter().any(|x| x.name == name) {
            // a name is one for the estate: said also where the other one is not seen
            return Err(format!("the name {name} is taken — `aoex vift update pool --name {name}` changes a pool of yours"));
        }
        if !parent.is_empty() {
            let up = find(pools, &w, &parent)?;
            if up.organisation != organisation {
                return Err(format!("the pool {parent} is {}'s: a pool lies in a pool of its own organisation", up.organisation));
            }
        }
        pools.push(q);
        Ok(())
    })?;
    let text = format!("pool {} made for {} — {}", p.name, p.organisation, limit_text(&p, &Amounts::new()));
    Ok(Done { json: p.to_json(), text, ok: true })
}

fn update(m: &ArgMatches) -> Result<Done, String> {
    let name = name_of(m, "name")?;
    let set = limits_of(m)?;
    if set.is_empty() {
        return Err("nothing to change: --cpus, --memory, --storage, --vms or --containers (none takes a limit away)".into());
    }
    let w = who();
    let (p, has) = change(|pools| {
        find(pools, &w, &name)?;
        let i = pools.iter().position(|p| p.name == name).ok_or_else(|| unknown(&name))?;
        for (k, v) in &set {
            match v {
                Some(v) => pools[i].limits.insert(k.to_string(), *v),
                None => pools[i].limits.remove(*k),
            };
        }
        let has = held(pools, &name);
        let a = above(&pools[i], &has);
        if !a.is_empty() {
            return Err(format!("the pool {name} holds {}: a limit is not set below what is held", a.join(", ")));
        }
        Ok((pools[i].clone(), has))
    })?;
    let text = format!("pool {} changed — {}", p.name, limit_text(&p, &has));
    Ok(Done { json: p.to_json(), text, ok: true })
}

fn delete(m: &ArgMatches) -> Result<Done, String> {
    let name = name_of(m, "name")?;
    let w = who();
    change(|pools| {
        let p = find(pools, &w, &name)?;
        if !p.shares.is_empty() {
            return Err(format!("the pool {name} holds {} share(s): `aoex vift show pool --name {name}` names them", p.shares.len()));
        }
        if let Some(c) = pools.iter().find(|c| c.parent == name) {
            return Err(format!("the pool {} lies in it", c.name));
        }
        pools.retain(|p| p.name != name);
        Ok(())
    })?;
    Ok(Done { json: json!({ "name": name, "deleted": true }), text: format!("pool {name} deleted"), ok: true })
}

fn list(_m: &ArgMatches) -> Result<Done, String> {
    let (w, pools) = (who(), read()?);
    let mine: Vec<&Pool> = pools.iter().filter(|p| w.sees(p)).collect();
    let body: Vec<Vec<String>> = mine.iter().map(|p| vec![p.name.clone(), p.organisation.clone(), if p.parent.is_empty() { "-".into() } else { p.parent.clone() }, p.shares.len().to_string(), limit_text(p, &held(&pools, &p.name))]).collect();
    let text = if mine.is_empty() { "no pool".to_string() } else { hosts::table(&["POOL", "ORGANISATION", "IN", "SHARES", "HELD OF LIMIT"], &body) };
    Ok(Done { json: json!({ "pools": mine.iter().map(|p| pool_json(&pools, p)).collect::<Vec<_>>() }), text, ok: true })
}

fn show(m: &ArgMatches) -> Result<Done, String> {
    let (name, w, pools) = (name_of(m, "name")?, who(), read()?);
    let p = find(&pools, &w, &name)?;
    let mut text = format!("pool {} of {} — {}\n", p.name, p.organisation, limit_text(p, &held(&pools, &name)));
    let body: Vec<Vec<String>> = p.shares.iter().map(|(u, s)| vec![u.clone(), s.kind.clone(), s.cpus.to_string(), s.memory_mib.to_string(), s.storage_bytes.to_string(), s.state.clone(), s.by.clone()]).collect();
    if !body.is_empty() {
        text.push_str(&hosts::table(&["WORKLOAD", "KIND", "VCPUS", "MEMORY MIB", "STORAGE BYTES", "STATE", "BY"], &body));
    }
    Ok(Done { json: pool_json(&pools, p), text, ok: true })
}

fn reserve_cmd(m: &ArgMatches) -> Result<Done, String> {
    let (pool, workload, kind) = (hosts::one(m, "pool"), hosts::one(m, "workload"), hosts::one(m, "kind"));
    let kind = if kind.is_empty() { "vm".to_string() } else { kind };
    if !["vm", "container"].contains(&kind.as_str()) {
        return Err(format!("--kind {kind}: vm or container"));
    }
    if workload.is_empty() {
        return Err("--workload: the VM's or container's URI".into());
    }
    let w = who();
    // A WORKLOAD THAT HAS A SHARE and names no pool changes that share (an
    // update to another size): what the call does not name stays as it is
    let has = read()?.iter().filter(|p| w.sees(p)).find_map(|p| p.shares.get(&workload).map(|s| (p.name.clone(), s.clone())));
    let pool = match (&has, pool.is_empty()) {
        (Some((p, _)), true) => p.clone(),
        _ => pool,
    };
    if pool.is_empty() {
        let required = setting("AO_VIFT_POOLS_REQUIRED").is_some_and(|v| v.trim() == "true");
        if required && !w.estate {
            return Err(format!("{} makes a {kind} in a pool only (vift.pools.required): --pool — `aoex vift list pools` names the pools", w.whose()));
        }
        return Ok(Done { json: json!({ "workload": workload, "pool": "", "reserved": false }), text: format!("{workload}: no pool named, nothing is held"), ok: true });
    }
    let memory = hosts::one(m, "memory");
    let storage = hosts::one(m, "storage");
    let was = has.as_ref().filter(|(p, _)| *p == pool).map(|(_, s)| s.clone());
    let old = was.clone().unwrap_or_default();
    let share = Share {
        kind,
        cpus: if hosts::one(m, "cpus").is_empty() { old.cpus } else { count(m, "cpus")? },
        memory_mib: if memory.is_empty() { old.memory_mib } else { size(&memory)? >> 20 },
        storage_bytes: if storage.is_empty() { old.storage_bytes } else { size(&storage)? },
        state: "reserved".into(),
        by: w.account.clone(),
        at: hosts::now(),
    };
    let s = share.clone();
    change(|pools| reserve(pools, &w, &pool, &workload, s))?;
    let mut v = share.to_json(&workload);
    v["pool"] = json!(pool);
    v["reserved"] = json!(true);
    if let Some(o) = &was {
        v["was"] = json!({ "cpus": o.cpus, "memory_mib": o.memory_mib, "storage_bytes": o.storage_bytes });
    }
    Ok(Done { json: v, text: format!("{workload}: a share of the pool {pool} is reserved — {} vCPUs, {} MiB memory, {} bytes storage", share.cpus, share.memory_mib, share.storage_bytes), ok: true })
}

fn confirm_cmd(m: &ArgMatches) -> Result<Done, String> {
    let (workload, w) = (hosts::one(m, "workload"), who());
    let pool = change(|pools| confirm(pools, &w, &workload))?;
    Ok(Done { json: json!({ "workload": workload, "pool": pool, "state": "held" }), text: format!("{workload}: its share of the pool {pool} is held"), ok: true })
}

fn release_cmd(m: &ArgMatches) -> Result<Done, String> {
    let (workload, w) = (hosts::one(m, "workload"), who());
    let pool = change(|pools| Ok(release(pools, &w, &workload)))?;
    let text = match &pool {
        Some(p) => format!("{workload}: its share of the pool {p} is given back"),
        None => format!("{workload} had no share of a pool"),
    };
    Ok(Done { json: json!({ "workload": workload, "pool": pool.clone().unwrap_or_default(), "released": pool.is_some() }), text, ok: true })
}

/// What `check pools` finds, over the pools the caller sees: a pool above
/// a limit, a reservation older than `after` seconds, a share whose
/// workload the inventory does not list (`listed`: `None` = not asked).
pub fn findings(pools: &[Pool], who: &Who, now: u64, after: u64, listed: Option<&BTreeSet<String>>) -> Vec<Value> {
    let mut out = Vec::new();
    for p in pools.iter().filter(|p| who.sees(p)) {
        let a = above(p, &held(pools, &p.name));
        if !a.is_empty() {
            out.push(json!({ "pool": p.name, "workload": "", "rule": "limit", "finding": format!("the pool {} holds {}", p.name, a.join(", ")) }));
        }
        for (u, s) in &p.shares {
            if s.state == "reserved" && now.saturating_sub(s.at) > after {
                out.push(json!({ "pool": p.name, "workload": u, "rule": "reserved", "finding": format!("{u} is reserved for {} s and not confirmed: its create did not say how it ended — `aoex vift confirm share --workload {u}` where it is there, `aoex vift release share --workload {u}` where it is not", now.saturating_sub(s.at)) }));
            } else if s.state == "held" && listed.is_some_and(|l| !l.contains(u)) {
                out.push(json!({ "pool": p.name, "workload": u, "rule": "gone", "finding": format!("{u} holds a share and the inventory does not list it — `aoex vift release share --workload {u}` gives it back") }));
            }
        }
    }
    out
}

fn check(_m: &ArgMatches) -> Result<Done, String> {
    let (w, pools) = (who(), read()?);
    let after = setting("AO_VIFT_POOLS_RESERVATION").and_then(|v| v.trim().parse().ok()).unwrap_or(900);
    // the inventory names what is there; where it does not answer, that is said and not guessed
    let listed = hosts::workload_uris();
    let found = findings(&pools, &w, hosts::now(), after, listed.as_ref().ok());
    let mut lines: Vec<String> = found.iter().map(|f| f["finding"].as_str().unwrap_or("").to_string()).collect();
    if let Err(why) = &listed {
        lines.push(format!("the inventory does not answer ({why}): whether every share's workload is there was not asked"));
    }
    let seen = pools.iter().filter(|p| w.sees(p)).count();
    let text = if lines.is_empty() { format!("{seen} pool(s): every one within its limits, every share confirmed and listed") } else { lines.join("\n") };
    Ok(Done { json: json!({ "pools": seen, "findings": found, "inventory": listed.is_ok() }), text, ok: found.is_empty() })
}

/// The pool commands; `None` = the path is none of them.
pub fn run(path: &str, m: &ArgMatches) -> Option<Result<Done, String>> {
    Some(match path {
        "create pool" => create(m),
        "update pool" => update(m),
        "delete pool" => delete(m),
        "list pools" => list(m),
        "show pool" => show(m),
        "check pools" => check(m),
        "reserve share" => reserve_cmd(m),
        "confirm share" => confirm_cmd(m),
        "release share" => release_cmd(m),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pool(name: &str, org: &str, parent: &str, limits: &[(&str, u64)]) -> Pool {
        Pool { name: name.into(), organisation: org.into(), parent: parent.into(), limits: limits.iter().map(|(k, v)| (k.to_string(), *v)).collect(), ..Pool::default() }
    }
    fn vm(cpus: u64, mib: u64) -> Share {
        Share { kind: "vm".into(), cpus, memory_mib: mib, state: "reserved".into(), by: "ann".into(), ..Share::default() }
    }
    fn of(org: &str) -> Who {
        Who { account: "ann".into(), organisation: org.into(), estate: false }
    }
    fn estate() -> Who {
        Who { account: "aoadm".into(), organisation: String::new(), estate: true }
    }

    // tests: reserve share, confirm share, release share
    #[test]
    fn a_share_above_a_limit_is_refused_and_changes_nothing() {
        let mut p = vec![pool("lab", "nokuma", "", &[("cpus", 8), ("memory_mib", 16384), ("vms", 3)])];
        reserve(&mut p, &of("nokuma"), "lab", "libvirt://a/system/one", vm(4, 8192)).unwrap();
        reserve(&mut p, &of("nokuma"), "lab", "libvirt://a/system/two", vm(4, 4096)).unwrap();
        let before = p.clone();
        let e = reserve(&mut p, &of("nokuma"), "lab", "libvirt://a/system/three", vm(1, 8192)).unwrap_err();
        assert_eq!(e, "the pool lab would hold 9 vCPUs of 8, 20480 MiB memory of 16384: libvirt://a/system/three gets no share");
        assert_eq!(p, before, "a refusal writes nothing");
        // what is only reserved counts as much as what is held: the create may still come up
        assert_eq!(confirm(&mut p, &of("nokuma"), "libvirt://a/system/one").unwrap(), "lab");
        assert!(reserve(&mut p, &of("nokuma"), "lab", "libvirt://a/system/three", vm(1, 1024)).is_err(), "two is reserved, not gone");
        assert_eq!(release(&mut p, &of("nokuma"), "libvirt://a/system/two"), Some("lab".into()));
        reserve(&mut p, &of("nokuma"), "lab", "libvirt://a/system/three", vm(4, 8192)).unwrap();
        assert_eq!(held(&p, "lab")["cpus"], 8);
        assert_eq!(release(&mut p, &of("nokuma"), "libvirt://a/system/two"), None, "given back once");
    }

    // tests: reserve share
    #[test]
    fn an_update_changes_the_share_it_has_and_a_larger_one_is_refused_with_the_old_one_kept() {
        let mut p = vec![pool("lab", "nokuma", "", &[("cpus", 8)])];
        reserve(&mut p, &of("nokuma"), "lab", "u", vm(4, 0)).unwrap();
        confirm(&mut p, &of("nokuma"), "u").unwrap();
        reserve(&mut p, &of("nokuma"), "lab", "u", vm(8, 0)).unwrap();
        assert_eq!((p[0].shares["u"].cpus, p[0].shares["u"].state.as_str()), (8, "held"), "its own share does not count twice, and stays held");
        assert!(reserve(&mut p, &of("nokuma"), "lab", "u", vm(9, 0)).is_err());
        assert_eq!(p[0].shares["u"].cpus, 8);
        assert_eq!(p[0].shares.len(), 1);
    }

    // tests: reserve share, list pools, show pool
    #[test]
    fn a_tenant_neither_sees_nor_uses_another_organisations_pool() {
        let mut p = vec![pool("lab", "nokuma", "", &[("cpus", 8)]), pool("shop", "brandt", "", &[("cpus", 8)])];
        let e = reserve(&mut p, &of("brandt"), "lab", "u", vm(1, 0)).unwrap_err();
        assert_eq!(e, unknown("lab"), "as a pool that is not there");
        assert_eq!(e, reserve(&mut p, &of("brandt"), "nowhere", "u", vm(1, 0)).unwrap_err().replace("nowhere", "lab"));
        assert!(reserve(&mut p, &of(""), "lab", "u", vm(1, 0)).is_err(), "an individual has no organisation's pool");
        reserve(&mut p, &of("nokuma"), "lab", "u", vm(1, 0)).unwrap();
        // the other one can neither confirm, release nor see it
        assert!(confirm(&mut p, &of("brandt"), "u").is_err());
        assert_eq!(release(&mut p, &of("brandt"), "u"), None);
        assert_eq!(p[0].shares.len(), 1);
        let e = reserve(&mut p, &of("brandt"), "shop", "u", vm(1, 0)).unwrap_err();
        assert!(!e.contains("lab"), "the other's pool is not named: {e}");
        assert!(findings(&p, &of("brandt"), 10_000, 900, None).is_empty(), "nor are its findings");
        assert!(of("nokuma").sees(&p[0]) && !of("nokuma").sees(&p[1]) && estate().sees(&p[0]) && estate().sees(&p[1]));
        reserve(&mut p, &estate(), "shop", "v", vm(1, 0)).unwrap();
    }

    // tests: create pool, reserve share
    #[test]
    fn what_a_pool_holds_counts_in_every_pool_above_it() {
        let mut p = vec![pool("nokuma", "nokuma", "", &[("cpus", 10)]), pool("dev", "nokuma", "nokuma", &[("cpus", 8)]), pool("test", "nokuma", "nokuma", &[("cpus", 8)])];
        reserve(&mut p, &of("nokuma"), "dev", "a", vm(6, 0)).unwrap();
        let e = reserve(&mut p, &of("nokuma"), "test", "b", vm(6, 0)).unwrap_err();
        assert_eq!(e, "the pool nokuma would hold 12 vCPUs of 10: b gets no share");
        reserve(&mut p, &of("nokuma"), "test", "b", vm(4, 0)).unwrap();
        assert_eq!(held(&p, "nokuma")["cpus"], 10);
        assert_eq!(held(&p, "dev")["cpus"], 6);
        let e = reserve(&mut p, &of("nokuma"), "test", "a", vm(1, 0)).unwrap_err();
        assert!(e.contains("has a share of the pool dev"), "one workload, one pool: {e}");
    }

    // tests: reserve share
    #[test]
    fn two_requests_at_the_same_moment_never_exceed_a_pool() {
        let d = tempfile::tempdir().unwrap();
        change_at(d.path(), |p| {
            p.push(pool("lab", "nokuma", "", &[("cpus", 10), ("vms", 100)]));
            Ok(())
        })
        .unwrap();
        let got: Vec<bool> = std::thread::scope(|s| {
            let hs: Vec<_> = (0..40).map(|i| { let d = d.path().to_path_buf(); s.spawn(move || change_at(&d, |p| reserve(p, &of("nokuma"), "lab", &format!("vm-{i}"), vm(1, 0))).is_ok()) }).collect();
            hs.into_iter().map(|h| h.join().unwrap()).collect()
        });
        assert_eq!(got.iter().filter(|ok| **ok).count(), 10, "ten fit, thirty are refused");
        let p = read_at(d.path()).unwrap();
        assert_eq!(held(&p, "lab")["cpus"], 10);
        assert_eq!(p[0].shares.len(), 10);
    }

    // tests: check pools
    #[test]
    fn a_create_that_never_said_how_it_ended_keeps_its_share_and_is_named() {
        let mut p = vec![pool("lab", "nokuma", "", &[("cpus", 4)])];
        reserve(&mut p, &of("nokuma"), "lab", "lost", Share { at: 1000, ..vm(4, 0) }).unwrap();
        // the host was lost in the middle: nobody confirms, nobody releases — the room stays taken
        assert!(reserve(&mut p, &of("nokuma"), "lab", "next", Share { at: 90_000, ..vm(1, 0) }).is_err());
        assert!(findings(&p, &of("nokuma"), 1500, 900, None).is_empty(), "not yet");
        let f = findings(&p, &of("nokuma"), 2000, 900, None);
        assert_eq!((f.len(), f[0]["rule"].as_str()), (1, Some("reserved")));
        confirm(&mut p, &of("nokuma"), "lost").unwrap();
        let listed: BTreeSet<String> = ["other".to_string()].into();
        assert_eq!(findings(&p, &of("nokuma"), 2000, 900, Some(&listed))[0]["rule"], "gone");
        assert!(findings(&p, &of("nokuma"), 2000, 900, Some(&["lost".to_string()].into())).is_empty());
    }

    #[test]
    fn a_size_has_its_unit() {
        assert_eq!(size("64GiB").unwrap() >> 20, 65536);
        assert_eq!(size("512MiB").unwrap(), 512 << 20);
        assert_eq!(size("1.5G").unwrap(), 3 << 29);
        assert!(size("12 parsecs").is_err() && size("GiB").is_err());
    }
}
