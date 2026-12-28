//! `aoex vift events --correlate true` — the events of both members
//! CORRELATED: many events that are the same become one.
//!
//! The correlator is the fleet's (family crlt, `crlt_lib::correlate`); the
//! suite gives it its events, its rules and its topology:
//!
//! - **The event**: a member's event with the attributes the rules match
//!   and key on — `member`, `command`, `outcome`, `target`, `user`,
//!   `source`, `host` and `asset` (the target: a VM, a container, a
//!   platform, a host).
//! - **The rules** ([`DEFAULT_RULES`], or the file the setting
//!   `vift.events.correlation` names, or `--rules`): what failed, was lost
//!   or stopped unexpectedly folds per asset, a dependent's events under
//!   its root; a refusal repeated is one event with its count.
//! - **The topology**: a workload depends on its platform, a platform and a
//!   workload on their host (`host:<name>` — the register's host, else the
//!   host the URI names). A host or a platform that failed is the root of
//!   what fails on it.
//! - **One notice** per correlated event (`--notify true`, through ntfr):
//!   `vift.events.correlated`, its dedup key the correlated event's id —
//!   sent when it opens, updated when a member joins, resolved when it
//!   closes.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use crlt_lib::correlate::{correlate_with, Correlated, CorrState, Correlator, Event as CEvent, RuleSet, Topology, Update};
use serde_json::{json, Value};

use crate::events::Event;
use crate::hosts::{self, Host};

/// The rules the suite ships.
pub const DEFAULT_RULES: &str = "\
rules:
  # what failed, was lost or stopped unexpectedly on an asset — and on what depends on it
  - name: failure
    match: { outcome: [failed, lost, unexpected] }
    key: [asset]
    asset: asset
    window: 10m
  # the same refusal again
  - name: refused
    match: { outcome: refused }
    key: [member, command, target]
    window: 10m
";

/// The setting `vift.events.correlation`: the rules file.
pub const RULES_ENV: &str = "AO_VIFT_EVENTS_CORRELATION";
/// Where the rules file lies when the setting names none.
pub const RULES_FILE: &str = "config/vift/correlation.yaml";

/// The rules in force and where they come from: `--rules`, the setting,
/// the estate's file, the shipped ones.
pub fn rules(given: &str, window: &str) -> Result<(RuleSet, String), String> {
    let named = if given.trim().is_empty() { hosts::setting_of("events.env", RULES_ENV).filter(|v| !v.trim().is_empty()) } else { Some(given.trim().to_string()) };
    let (set, from) = match named {
        Some(p) => (RuleSet::load(std::path::Path::new(&p)).map_err(|e| format!("the rules {p}: {e}"))?, p),
        None => {
            let p = fndn_prim::place::Roots::now().home().join(RULES_FILE);
            if p.is_file() {
                (RuleSet::load(&p).map_err(|e| format!("the rules {}: {e}", p.display()))?, p.display().to_string())
            } else {
                (RuleSet::from_yaml(DEFAULT_RULES).map_err(|e| format!("the shipped rules: {e}"))?, "shipped".to_string())
            }
        }
    };
    if window.trim().is_empty() {
        return Ok((set, from));
    }
    let w = crlt_lib::correlate::parse_window(window.trim()).map_err(|e| format!("--window {window}: {e}"))?;
    Ok((set.with_window(w), from))
}

/// The host an event's target is on: the register's host whose platforms
/// or address the target names, else the host its URI names.
fn host_of(target: &str, registered: &[(Host, Vec<String>)]) -> String {
    if let Some(h) = target.strip_prefix("host:") {
        return h.to_string();
    }
    let at = hosts::host_part(target);
    for (h, uris) in registered {
        let address = hosts::host_part(&h.address);
        if uris.iter().any(|u| target == u || target.strip_prefix(u.as_str()).is_some_and(|r| r.starts_with('/'))) || (!at.is_empty() && (at == h.name || (!address.is_empty() && at == address))) {
            return h.name.clone();
        }
    }
    at
}

/// What the correlator needs beside the events: the hosts with the URIs of
/// the platforms on them, and every platform's URI.
#[derive(Default)]
pub struct Estate {
    registered: Vec<(Host, Vec<String>)>,
    platforms: Vec<String>,
}

impl Estate {
    pub fn new(hosts: Vec<Host>, platforms: &[Value]) -> Self {
        let uri = |p: &Value| p["uri"].as_str().map(str::to_string).filter(|u| !u.is_empty());
        Estate { registered: hosts.into_iter().map(|h| { let on = platforms.iter().filter(|p| hosts::on_host(p, &h)).filter_map(uri).collect(); (h, on) }).collect(), platforms: platforms.iter().filter_map(uri).collect() }
    }
    /// Here: the register and the inventory's platforms (without them the URIs still tell).
    pub fn here() -> Self {
        Estate::new(hosts::read().unwrap_or_default(), &hosts::platform_rows().unwrap_or_default())
    }
    /// The platform a target lies under: the longest known URI before it,
    /// else the URI without its last part.
    fn platform_of(&self, target: &str) -> Option<String> {
        let known = self.platforms.iter().filter(|u| target.strip_prefix(u.as_str()).is_some_and(|r| r.starts_with('/'))).max_by_key(|u| u.len()).cloned();
        known.or_else(|| {
            let (scheme, rest) = target.split_once("://")?;
            let (up, leaf) = rest.rsplit_once('/')?;
            (!leaf.is_empty() && !up.is_empty()).then(|| format!("{scheme}://{up}"))
        })
    }
    /// What an asset depends on: its platform, and its host.
    fn upstream(&self, asset: &str) -> Vec<String> {
        if asset.starts_with("host:") || asset.is_empty() {
            return Vec::new();
        }
        let mut up = Vec::new();
        if !self.platforms.iter().any(|p| p == asset) {
            up.extend(self.platform_of(asset));
        }
        let h = host_of(asset, &self.registered);
        if !h.is_empty() {
            up.push(format!("host:{h}"));
        }
        up
    }
    /// The topology of these events' assets (the platforms between included).
    pub fn topology(&self, events: &[CEvent]) -> Topology {
        let mut edges: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut todo: Vec<String> = events.iter().filter_map(|e| e.attrs.get("asset").cloned()).collect();
        while let Some(a) = todo.pop() {
            if edges.contains_key(&a) {
                continue;
            }
            let up = self.upstream(&a);
            todo.extend(up.iter().cloned());
            edges.insert(a, up);
        }
        Topology::new(edges)
    }
}

/// The members' events as the correlator reads them, the oldest first, and
/// each one's row by its id. An event without a time it can read is left
/// out and counted.
pub fn events_of(shown: &[Event], estate: &Estate) -> (Vec<CEvent>, BTreeMap<String, Value>, usize) {
    let mut out = Vec::new();
    let mut rows = BTreeMap::new();
    let mut skipped = 0;
    for e in shown.iter().rev() {
        let at = e.row["at"].as_str().unwrap_or("");
        let Ok(t) = DateTime::parse_from_rfc3339(at).map(|t| t.with_timezone(&Utc)) else {
            skipped += 1;
            continue;
        };
        let cell = |k: &str| e.row[k].as_str().unwrap_or("").to_string();
        let target = cell("target");
        let base = format!("{}:{at}:{}:{target}", e.member, cell("command"));
        let mut id = base.clone();
        let mut n = 1;
        while rows.contains_key(&id) {
            n += 1;
            id = format!("{base}#{n}");
        }
        let mut c = CEvent::new(id.clone(), t).attr("member", e.member).attr("command", cell("command")).attr("outcome", cell("outcome")).attr("user", cell("user"));
        let source = cell("source");
        c = c.attr("source", if source.is_empty() { "member".to_string() } else { source });
        if !target.is_empty() {
            let host = host_of(&target, &estate.registered);
            c = c.attr("target", target.clone()).attr("asset", target);
            if !host.is_empty() {
                c = c.attr("host", host);
            }
        }
        let mut row = e.row.clone();
        if let Some(o) = row.as_object_mut() {
            o.insert("member".into(), json!(e.member));
            o.insert("id".into(), json!(id));
        }
        rows.insert(id, row);
        out.push(c);
    }
    (out, rows, skipped)
}

/// The correlated events of a list, the newest first; `folded` keeps only
/// those a rule made (more than a single event passed through).
pub fn fold(events: &[CEvent], rules: &RuleSet, estate: &Estate, now: Option<DateTime<Utc>>, folded: bool) -> Vec<Correlated> {
    let mut all: Vec<Correlated> = correlate_with(events, rules, &estate.topology(events), now).into_iter().filter(|c| c.merged_into.is_none() && (!folded || c.rule != "unmatched")).collect();
    all.sort_by(|a, b| b.last_seen.cmp(&a.last_seen).then(a.id.cmp(&b.id)));
    all
}

fn stamp(t: &DateTime<Utc>) -> String {
    t.format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

/// A correlated event's line: when, how many, its rule, what it is about,
/// its root and symptoms, its state.
pub fn line(c: &Correlated) -> String {
    let key = c.key.values().cloned().collect::<Vec<_>>().join(" ");
    let about = match &c.root {
        Some(r) if !c.symptoms.is_empty() => format!("{r} ← {}", c.symptoms.join(", ")),
        _ => key,
    };
    let span = if c.count > 1 { format!("{} … {}", stamp(&c.first_seen), stamp(&c.last_seen)) } else { stamp(&c.first_seen) };
    format!("{span}  ×{:<3}  {:<9}  {:<6}  {about}  [{}]", c.count, c.rule, if c.state == CorrState::Open { "open" } else { "closed" }, c.id)
}

/// A correlated event as JSON, its members' events with it.
pub fn json_of(c: &Correlated, rows: &BTreeMap<String, Value>) -> Value {
    let mut v = serde_json::to_value(c).unwrap_or(Value::Null);
    v["first_seen"] = json!(stamp(&c.first_seen));
    v["last_seen"] = json!(stamp(&c.last_seen));
    v["events"] = json!(c.members.iter().filter_map(|m| rows.get(m)).collect::<Vec<_>>());
    v
}

/// THE ONE NOTICE of a correlated event (through ntfr): triggered when it
/// opens, updated when a member joins, resolved when it closes — one dedup
/// key, the correlated event's id, whatever its members are.
pub fn notice(c: &Correlated, action: &str) -> fndn_prim::call::ntfr::Notice {
    use fndn_prim::call::ntfr::Notice;
    let what = match &c.root {
        Some(r) if !c.symptoms.is_empty() => format!("{r} and {} that depend on it", c.symptoms.len()),
        _ => c.key.get("asset").or_else(|| c.key.get("target")).cloned().unwrap_or_else(|| c.id.clone()),
    };
    let severity = if c.rule == "refused" { "warning" } else { "error" };
    let mut n = Notice::new("vift.events.correlated", severity, format!("{} event(s) of {what} ({})", c.count, c.rule))
        .text(format!("first {} · last {} · {} event(s){}", stamp(&c.first_seen), stamp(&c.last_seen), c.count, if c.symptoms.is_empty() { String::new() } else { format!(" · symptoms: {}", c.symptoms.join(", ")) }))
        .label("correlated", &c.id)
        .field("rule", &c.rule)
        .field("count", c.count.to_string())
        .field("root", c.root.clone().unwrap_or_default())
        .action(action)
        .dedup(format!("vift.events:{}", c.id));
    for (k, v) in &c.key {
        n = n.field(k, v);
    }
    n
}

/// Tell one notice; (taken, why not).
pub fn tell(c: &Correlated, action: &str) -> (bool, Option<String>) {
    let sent = fndn_prim::call::ntfr::send_within(&notice(c, action), std::time::Duration::from_secs(10));
    (sent.ok(), sent.failure(Some("the notifier failed")))
}

/// The action a notifier takes for an update, and its word in the stream.
pub fn action_of(u: &Update) -> (&'static str, &'static str) {
    match u {
        Update::Opened(_) => ("trigger", "opened"),
        Update::Updated(_) => ("update", "updated"),
        Update::Closed(_) => ("resolve", "closed"),
    }
}

/// THE STANDING FORM (`--follow true --correlate true`): the correlator
/// kept over the stream — every event pushed, the clock ticked each round.
pub struct Standing {
    correlator: Correlator,
    estate: Estate,
    topology: Topology,
    pub rows: BTreeMap<String, Value>,
    notify: bool,
}

impl Standing {
    pub fn new(rules: RuleSet, estate: Estate, notify: bool) -> Self {
        Standing { correlator: Correlator::new(rules), estate, topology: Topology::default(), rows: BTreeMap::new(), notify }
    }
    /// New events (the newest first, as the members give them) folded in at `now`:
    /// the updates a rule made, each told once when `--notify true`.
    pub fn round(&mut self, new: &[Event], now: DateTime<Utc>) -> Vec<Update> {
        let (events, rows, _) = events_of(new, &self.estate);
        let mut ups = Vec::new();
        if !events.is_empty() {
            // the topology grows with the assets seen
            for (a, up) in self.estate.topology(&events).depends_on {
                self.topology.depends_on.entry(a).or_insert(up);
            }
            self.correlator = std::mem::take(&mut self.correlator).with_topology(self.topology.clone());
        }
        for (id, row) in rows {
            self.rows.insert(id, row);
        }
        for e in events {
            ups.extend(self.correlator.push(e));
        }
        ups.extend(self.correlator.tick(now));
        let ups: Vec<Update> = ups.into_iter().filter(|u| u.event().rule != "unmatched").collect();
        if self.notify {
            for u in &ups {
                if let (false, Some(why)) = tell(u.event(), action_of(u).0) {
                    eprintln!("aoex vift events: {} not notified: {why}", u.event().id);
                }
            }
        }
        ups
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev(member: &'static str, at: &str, command: &str, target: &str, outcome: &str) -> Event {
        Event { member, row: json!({ "at": at, "command": command, "target": target, "outcome": outcome, "detail": "", "user": "ada" }) }
    }

    fn estate() -> Estate {
        let kvm1 = Host { name: "kvm1".into(), address: "root@kvm1.example".into(), connections: vec!["kvm1-podman".into()], ..Host::default() };
        Estate::new(vec![kvm1], &[json!({ "uri": "libvirt+ssh://kvm1/system", "name": "kvm1-libvirt", "node": "" }), json!({ "uri": "podman:///user", "name": "kvm1-podman", "node": "" })])
    }

    fn shipped() -> RuleSet {
        RuleSet::from_yaml(DEFAULT_RULES).unwrap()
    }

    // tests: events
    #[test]
    fn a_refusal_repeated_is_one_event_with_its_count_and_first_and_last() {
        // EC1: the same refusal three times within the window, the newest first as the members give them
        let shown = vec![
            ev("vvft", "2026-12-12T10:04:00Z", "start vm", "libvirt+ssh://kvm1/system/web01", "refused"),
            ev("vvft", "2026-12-12T10:02:00Z", "start vm", "libvirt+ssh://kvm1/system/web01", "refused"),
            ev("vcft", "2026-12-12T10:01:00Z", "start container", "podman:///user/web", "ok"),
            ev("vvft", "2026-12-12T10:00:00Z", "start vm", "libvirt+ssh://kvm1/system/web01", "refused"),
        ];
        let (events, rows, skipped) = events_of(&shown, &estate());
        assert_eq!((events.len(), rows.len(), skipped), (4, 4, 0));
        let all = fold(&events, &shipped(), &estate(), None, false);
        assert_eq!(all.len(), 2, "{all:?}");
        let c = all.iter().find(|c| c.rule == "refused").unwrap();
        assert_eq!((c.count, stamp(&c.first_seen), stamp(&c.last_seen)), (3, "2026-12-12T10:00:00Z".to_string(), "2026-12-12T10:04:00Z".to_string()));
        assert_eq!(c.id, "refused:start vm/vvft/libvirt+ssh://kvm1/system/web01@20261212T100000Z");
        // what no rule takes passes through as one event; `folded` leaves it out
        assert_eq!(all.iter().filter(|c| c.rule == "unmatched").count(), 1);
        assert_eq!(fold(&events, &shipped(), &estate(), None, true).len(), 1);
        // the members' events come with it
        assert_eq!(json_of(c, &rows)["events"].as_array().unwrap().len(), 3);
        assert!(line(c).contains("×3") && line(c).contains("refused"), "{}", line(c));
        // outside the window it is a new one
        let late = vec![ev("vvft", "2026-12-12T10:30:00Z", "start vm", "libvirt+ssh://kvm1/system/web01", "refused"), ev("vvft", "2026-12-12T10:00:00Z", "start vm", "libvirt+ssh://kvm1/system/web01", "refused")];
        assert_eq!(fold(&events_of(&late, &estate()).0, &shipped(), &estate(), None, true).len(), 2);
    }

    // tests: events
    #[test]
    fn what_fails_on_a_lost_platform_and_its_host_is_grouped_under_the_root() {
        // EC2 + EC3: across both members and several assets — the host fails to recover, its platform is lost, a VM and a container on it fail
        let shown = vec![
            ev("vcft", "2026-12-12T10:03:00Z", "start container", "podman:///user/web", "failed"),
            ev("vvft", "2026-12-12T10:02:00Z", "watch events", "libvirt+ssh://kvm1/system/web01", "unexpected"),
            ev("vvft", "2026-12-12T10:01:00Z", "watch events", "libvirt+ssh://kvm1/system", "lost"),
            ev("vvft", "2026-12-12T10:00:00Z", "recover host", "host:kvm1", "failed"),
            ev("vvft", "2026-12-12T10:00:30Z", "start vm", "libvirt+ssh://kvm2/system/db01", "failed"),
        ];
        let e = estate();
        let (events, _, _) = events_of(&shown, &e);
        // the topology: the VM under its platform and its host, the engine a connection of the host
        let t = e.topology(&events);
        assert_eq!(t.depends_on["libvirt+ssh://kvm1/system/web01"], ["libvirt+ssh://kvm1/system", "host:kvm1"]);
        assert_eq!(t.depends_on["podman:///user/web"], ["podman:///user", "host:kvm1"]);
        assert_eq!(t.depends_on["podman:///user"], ["host:kvm1"]);
        let all = fold(&events, &shipped(), &e, None, true);
        assert_eq!(all.len(), 2, "{all:#?}");
        let root = all.iter().find(|c| c.root.as_deref() == Some("host:kvm1")).unwrap();
        assert_eq!(root.count, 4);
        assert_eq!(root.symptoms, ["libvirt+ssh://kvm1/system", "libvirt+ssh://kvm1/system/web01", "podman:///user/web"]);
        assert!(line(root).contains("host:kvm1 ← libvirt+ssh://kvm1/system, "), "{}", line(root));
        // another host's failure is its own
        let other = all.iter().find(|c| c.root.is_none()).unwrap();
        assert_eq!((other.count, other.key["asset"].as_str()), (1, "libvirt+ssh://kvm2/system/db01"));
        // the one notice: its dedup key is the correlated event's, not a member's
        let n = notice(root, "trigger");
        assert_eq!((n.event.as_str(), n.severity.as_str(), n.dedup.as_deref()), ("vift.events.correlated", "error", Some(format!("vift.events:{}", root.id).as_str())));
        assert!(n.title.contains("4 event(s) of host:kvm1 and 3 that depend on it"), "{}", n.title);
    }

    // tests: events
    #[test]
    fn the_standing_form_opens_updates_and_closes() {
        // EC4: the stream — a round opens, the next updates, the window's end closes
        let mut s = Standing::new(shipped(), estate(), false);
        let t = |x: &str| DateTime::parse_from_rfc3339(x).unwrap().with_timezone(&Utc);
        let ups = s.round(&[ev("vvft", "2026-12-12T10:00:00Z", "start vm", "libvirt+ssh://kvm1/system/web01", "refused"), ev("vcft", "2026-12-12T10:00:00Z", "list containers", "podman:///user", "ok")], t("2026-12-12T10:00:02Z"));
        assert_eq!(ups.iter().map(|u| action_of(u).1).collect::<Vec<_>>(), ["opened"], "what no rule takes is not in the stream");
        let ups = s.round(&[ev("vvft", "2026-12-12T10:00:03Z", "start vm", "libvirt+ssh://kvm1/system/web01", "refused")], t("2026-12-12T10:00:04Z"));
        assert_eq!(ups.iter().map(|u| (action_of(u).1, u.event().count)).collect::<Vec<_>>(), [("updated", 2)]);
        assert!(s.round(&[], t("2026-12-12T10:05:00Z")).is_empty());
        let ups = s.round(&[], t("2026-12-12T10:10:04Z"));
        assert_eq!(ups.iter().map(|u| action_of(u)).collect::<Vec<_>>(), [("resolve", "closed")]);
        // the root comes after its symptom: the symptom's event is merged into the root's
        let mut s = Standing::new(shipped(), estate(), false);
        s.round(&[ev("vvft", "2026-12-12T11:00:00Z", "watch events", "libvirt+ssh://kvm1/system/web01", "unexpected")], t("2026-12-12T11:00:01Z"));
        let ups = s.round(&[ev("vvft", "2026-12-12T11:00:05Z", "watch events", "libvirt+ssh://kvm1/system", "lost")], t("2026-12-12T11:00:06Z"));
        let open: Vec<&Correlated> = ups.iter().filter(|u| action_of(u).1 != "closed").map(|u| u.event()).collect();
        assert!(open.iter().any(|c| c.root.as_deref() == Some("libvirt+ssh://kvm1/system") && c.count == 2), "{ups:#?}");
    }

    #[test]
    fn the_rules_are_the_shipped_ones_a_file_or_refused() {
        let d = std::env::temp_dir().join(format!("vift-correlate-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let f = d.join("rules.yaml");
        std::fs::write(&f, "rules:\n  - name: by-host\n    key: [host]\n    window: 1h\n").unwrap();
        let (set, from) = rules(f.to_str().unwrap(), "").unwrap();
        assert_eq!((set.rules.len(), set.rules[0].name.as_str(), from.as_str()), (1, "by-host", f.to_str().unwrap()));
        // a rule of one's own: every event of a host is one, whatever the member (EC2)
        let shown = vec![ev("vcft", "2026-12-12T10:03:00Z", "start container", "podman:///user/web", "ok"), ev("vvft", "2026-12-12T10:02:00Z", "stop vm", "libvirt+ssh://kvm1/system/web01", "ok")];
        let all = fold(&events_of(&shown, &estate()).0, &set, &estate(), None, true);
        assert_eq!((all.len(), all[0].count, all[0].key["host"].as_str()), (1, 2, "kvm1"));
        assert_eq!(rules(f.to_str().unwrap(), "30s").unwrap().0.rules[0].window, chrono::Duration::seconds(30));
        assert!(rules(f.to_str().unwrap(), "soon").unwrap_err().contains("--window soon"));
        std::fs::write(&f, "rules:\n  - name: broken\n").unwrap();
        assert!(rules(f.to_str().unwrap(), "").unwrap_err().contains("the rules"));
        assert!(rules("/nowhere/rules.yaml", "").is_err());
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(shipped().rules.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["failure", "refused"]);
    }
}
