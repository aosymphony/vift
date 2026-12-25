//! `aoex vift events` — the events of both members in one stream.
//!
//! Each member keeps its own append-only record (`aoex vvft list events`,
//! `aoex vcft list events`): every change it made or refused, and what it
//! heard of a platform it follows. The suite keeps none: it asks both, puts
//! their events in one order of time, says of each which member it is, and
//! — with `--follow true` — asks again every few seconds and prints what is new.
//!
//! - A member that does not answer is named; the other's events are shown
//!   all the same. No member answering is a failure.
//! - `--host`: the events whose target is a platform or engine on that host
//!   (the inventory's platforms, as `list platforms --host` finds them) or
//!   names the host or its address.

use std::time::{Duration, Instant};

use clap::ArgMatches;
use serde_json::{json, Value};

use crate::hosts::{self, Host};

/// The members asked, in the order a tie in time is shown.
const MEMBERS: [&str; 2] = ["vvft", "vcft"];
/// How many events without `--limit`.
const LIMIT: usize = 100;
/// How many of a member's newest events a round of `--follow true` reads.
const WINDOW: usize = 500;
/// The pause between two rounds of `--follow true`.
const PAUSE: Duration = Duration::from_secs(2);

/// One event of a member, as the stream shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub member: &'static str,
    pub row: Value,
}

impl Event {
    fn at(&self) -> &str {
        self.row["at"].as_str().unwrap_or("")
    }
    fn cell(&self, k: &str) -> String {
        self.row[k].as_str().unwrap_or("").to_string()
    }
    /// Where the event comes from: `member` — an operation of the member
    /// itself; else what the member names (`platform`: heard in a
    /// platform's or an engine's own stream).
    pub fn source(&self) -> String {
        let s = self.cell("source");
        if s.is_empty() {
            "member".to_string()
        } else {
            s
        }
    }
    fn json(&self) -> Value {
        let mut v = self.row.clone();
        if let Some(o) = v.as_object_mut() {
            o.insert("member".into(), json!(self.member));
            o.insert("source".into(), json!(self.source()));
        }
        v
    }
    /// The line of the stream: time, member, outcome, command, target, detail.
    pub(crate) fn line(&self) -> String {
        let detail = self.cell("detail");
        // what a platform itself said is marked: nobody asked for it through AO
        let source = self.source();
        let heard = if source == "member" { String::new() } else { format!("  ← {source}") };
        let head = format!("{}  {:<4}  {:<10}  {}  {}{heard}", self.at(), self.member, self.cell("outcome"), self.cell("command"), self.cell("target"));
        if detail.is_empty() {
            head.trim_end().to_string()
        } else {
            format!("{head}  — {detail}")
        }
    }
}

/// `--source`: `member` (the members' own operations) or `platform` (what
/// the platforms and engines themselves said); empty = both.
pub fn source_of(given: &str) -> Result<Option<String>, String> {
    match given.trim() {
        "" | "all" => Ok(None),
        s @ ("member" | "platform") => Ok(Some(s.to_string())),
        other => Err(format!("--source {other}: member (the members' own operations), platform (what the platforms and engines themselves said) or empty for both")),
    }
}

/// `--limit`: a count from 1, empty = 100.
pub fn limit_of(given: &str) -> Result<usize, String> {
    if given.trim().is_empty() {
        return Ok(LIMIT);
    }
    match given.trim().parse::<usize>() {
        Ok(n) if n > 0 => Ok(n),
        _ => Err(format!("--limit {given}: a count from 1")),
    }
}

/// `--duration`: how long `--follow` stays (`30s`, `5m`, `2h`, a bare
/// number is seconds); empty = until it is stopped.
pub fn duration_of(given: &str) -> Result<Option<Duration>, String> {
    let g = given.trim();
    if g.is_empty() {
        return Ok(None);
    }
    let (n, unit) = match g.char_indices().find(|(_, c)| !c.is_ascii_digit()) {
        Some((i, _)) => g.split_at(i),
        None => (g, "s"),
    };
    let secs = match (n.parse::<u64>(), unit) {
        (Ok(n), "s") => n,
        (Ok(n), "m") => n * 60,
        (Ok(n), "h") => n * 3600,
        _ => return Err(format!("--duration {given}: a time like 30s, 5m, 2h")),
    };
    if secs == 0 {
        return Err(format!("--duration {given}: longer than nothing"));
    }
    Ok(Some(Duration::from_secs(secs)))
}

/// One member's newest events (`aoex <member> list events --limit n --output json`).
pub(crate) fn ask(member: &'static str, n: usize) -> Result<Vec<Event>, String> {
    let via = hosts::aoex();
    let (prog, pre) = via.split_first().ok_or("no program")?;
    let n = n.to_string();
    let done = fndn_prim::call::Call::program(prog).args(pre).args([member, "list", "events", "--limit", n.as_str(), "--output", "json"]).timeout(Duration::from_secs(120)).run();
    let e = done.exit().ok_or_else(|| format!("{prog}: {done:?}"))?;
    if !e.success() {
        let why = e.stderr_text();
        return Err(why.trim().lines().last().unwrap_or("no reason given").to_string());
    }
    let v: Value = serde_json::from_str(e.stdout_text().trim()).map_err(|err| format!("`aoex {member} list events`: not JSON ({err})"))?;
    Ok(v["events"].as_array().cloned().unwrap_or_default().into_iter().map(|row| Event { member, row }).collect())
}

/// Both members' events in one order: the newest first; at the same time
/// vvft's before vcft's, each member's in the order it gave them.
pub fn merged(per_member: Vec<Vec<Event>>) -> Vec<Event> {
    let mut all: Vec<Event> = per_member.into_iter().flatten().collect();
    // the sort is stable: a member's own order within one second is kept
    all.sort_by(|a, b| b.at().cmp(a.at()));
    all
}

/// What `--host` lets through: the URIs of the platforms and engines on the
/// host, and the host's name and address.
pub struct OnHost {
    host: Host,
    uris: Vec<String>,
}

impl OnHost {
    pub fn new(host: Host, platforms: &[Value]) -> Self {
        let uris = platforms.iter().filter(|p| hosts::on_host(p, &host)).filter_map(|p| p["uri"].as_str().map(str::to_string)).filter(|u| !u.is_empty()).collect();
        OnHost { host, uris }
    }
    /// Is the event's target on the host: under one of its platforms' URIs,
    /// or a URI that names the host or its address.
    pub fn passes(&self, target: &str) -> bool {
        if self.uris.iter().any(|u| target == u || target.strip_prefix(u.as_str()).is_some_and(|rest| rest.starts_with('/'))) {
            return true;
        }
        let at = hosts::host_part(target);
        let address = hosts::host_part(&self.host.address);
        !at.is_empty() && (at == self.host.name || (!address.is_empty() && at == address))
    }
}

/// What one member has shown already: the time of its newest event and how
/// many events of that very second were shown.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seen {
    at: String,
    count: usize,
}

/// The events of a member's newest-first list that were not shown yet,
/// and what is seen after them. A record only grows: what is newer than the
/// newest shown is new, and so is what came into the newest second since.
pub fn fresh(list: &[Event], seen: &Seen) -> (Vec<Event>, Seen) {
    let newer: Vec<Event> = list.iter().filter(|e| e.at() > seen.at.as_str()).cloned().collect();
    let same: Vec<&Event> = list.iter().filter(|e| e.at() == seen.at.as_str()).collect();
    let more = same.len().saturating_sub(seen.count);
    let mut new = newer.clone();
    new.extend(same.iter().take(more).map(|e| (*e).clone()));
    let after = match newer.first() {
        Some(top) => Seen { at: top.at().to_string(), count: newer.iter().filter(|e| e.at() == top.at()).count() },
        None => Seen { at: seen.at.clone(), count: seen.count.max(same.len()) },
    };
    (new, after)
}

fn one(m: &ArgMatches, k: &str) -> String {
    m.try_get_one::<String>(k).ok().flatten().map(|v| v.trim().to_string()).unwrap_or_default()
}

pub(crate) fn filter(m: &ArgMatches) -> Result<Option<OnHost>, String> {
    let given = one(m, "host");
    if given.is_empty() {
        return Ok(None);
    }
    let name = hosts::host_name(&given).map_err(|e| e.replace("--name", "--host"))?;
    let host = hosts::read()?.into_iter().find(|h| h.name == name).unwrap_or(Host { name, ..Host::default() });
    // the inventory names the platforms on the host; without it the host's own name and address still tell
    let platforms = hosts::platform_rows().unwrap_or_default();
    Ok(Some(OnHost::new(host, &platforms)))
}

/// `events`: both members' events merged; with `--follow true` the stream.
pub fn run(m: &ArgMatches, output: &str) -> Result<bool, String> {
    let limit = limit_of(&one(m, "limit"))?;
    let stay = duration_of(&one(m, "duration"))?;
    let follow = m.try_get_one::<bool>("follow").ok().flatten().copied().unwrap_or(false);
    if stay.is_some() && !follow {
        return Err("--duration: how long --follow stays — give --follow true with it".into());
    }
    let on = filter(m)?;
    let source = source_of(&one(m, "source"))?;
    let passes = |e: &Event| on.as_ref().is_none_or(|o| o.passes(&e.cell("target"))) && source.as_ref().is_none_or(|s| (e.source() == "member") == (s == "member"));

    let mut silent: Vec<(&str, String)> = Vec::new();
    let mut lists: Vec<Vec<Event>> = Vec::new();
    for member in MEMBERS {
        match ask(member, if follow { WINDOW.max(limit) } else { limit }) {
            Ok(l) => lists.push(l),
            Err(why) => {
                eprintln!("aoex vift events: {member} does not answer ({why}) — its events are not in the stream");
                silent.push((member, why));
                lists.push(Vec::new());
            }
        }
    }
    if silent.len() == MEMBERS.len() {
        return Err("no member answers — `aoex vift members` says which are installed here".into());
    }
    let shown: Vec<Event> = merged(lists.iter().map(|l| l.iter().filter(|e| passes(e)).cloned().collect()).collect()).into_iter().take(limit).collect();

    // CORRELATED: many events that are the same are one (module correlate)
    let correlate = m.try_get_one::<bool>("correlate").ok().flatten().copied().unwrap_or(false);
    let notify = m.try_get_one::<bool>("notify").ok().flatten().copied().unwrap_or(false);
    let (rules_given, window, id) = (one(m, "rules"), one(m, "window"), one(m, "id"));
    if !correlate {
        if notify || !rules_given.is_empty() || !window.is_empty() || !id.is_empty() {
            return Err("--notify, --rules, --window and --id belong to the correlated events — give --correlate true with them".into());
        }
    } else {
        use crate::correlate as co;
        let (rules, from) = co::rules(&rules_given, &window)?;
        let estate = co::Estate::here();
        let members: Vec<Value> = MEMBERS.iter().map(|m| json!({ "family": m, "answered": !silent.iter().any(|(s, _)| s == m), "why": silent.iter().find(|(s, _)| s == m).map(|(_, w)| w.clone()) })).collect();
        if !follow {
            let (events, rows, skipped) = co::events_of(&shown, &estate);
            let all = co::fold(&events, &rules, &estate, Some(chrono::Utc::now()), false);
            let found: Vec<&crlt_lib::correlate::Correlated> = all.iter().filter(|c| id.is_empty() || c.id == id).collect();
            if !id.is_empty() && found.is_empty() {
                return Err(format!("--id {id}: no correlated event of this id among the newest {limit} events — `aoex vift events --correlate true` lists them"));
            }
            let mut told = 0;
            if notify {
                // one notice per correlated event a rule made, whatever its members
                for c in found.iter().filter(|c| c.rule != "unmatched") {
                    match co::tell(c, if c.state == crlt_lib::correlate::CorrState::Open { "trigger" } else { "resolve" }) {
                        (true, _) => told += 1,
                        (false, Some(why)) => eprintln!("aoex vift events: {} not notified: {why}", c.id),
                        (false, None) => {}
                    }
                }
            }
            let folded = found.iter().filter(|c| c.count > 1).count();
            let v = json!({ "correlated": found.iter().map(|c| co::json_of(c, &rows)).collect::<Vec<_>>(), "events": events.len(), "folded": folded, "skipped": skipped, "notified": told, "rules": from, "members": members });
            let mut lines: Vec<String> = Vec::new();
            for c in &found {
                lines.push(co::line(c));
                // one correlated event asked for: its members under it
                if !id.is_empty() {
                    lines.extend(c.members.iter().filter_map(|m| rows.get(m)).map(|r| format!("    {}", Event { member: MEMBERS.iter().copied().find(|x| r["member"] == *x).unwrap_or("vvft"), row: r.clone() }.line())));
                }
            }
            let text = if found.is_empty() { "no event".to_string() } else { format!("{}\n{} event(s) in {} correlated event(s), {} of them of more than one event — rules: {from}", lines.join("\n"), events.len(), found.len(), folded) };
            vift_lib_core::report(output, &v, &text);
            return Ok(true);
        }
        // the standing form: the correlator kept over the stream
        let mut standing = co::Standing::new(rules, estate, notify);
        let say = |u: &crlt_lib::correlate::Update, rows: &std::collections::BTreeMap<String, Value>| {
            if output == "json" {
                println!("{}", json!({ "update": co::action_of(u).1, "event": co::json_of(u.event(), rows) }));
            } else {
                println!("{:<7}  {}", co::action_of(u).1, co::line(u.event()));
            }
        };
        for u in standing.round(&shown, chrono::Utc::now()) {
            say(&u, &standing.rows);
        }
        let mut seen: Vec<Seen> = lists.iter().map(|l| fresh(l, &Seen::default()).1).collect();
        let until = stay.map(|d| Instant::now() + d);
        loop {
            use std::io::Write;
            let _ = std::io::stdout().flush();
            let left = until.map(|u| u.saturating_duration_since(Instant::now()));
            if left.is_some_and(|l| l.is_zero()) {
                return Ok(true);
            }
            std::thread::sleep(left.map_or(PAUSE, |l| l.min(PAUSE)));
            let mut round: Vec<Vec<Event>> = Vec::new();
            for (i, member) in MEMBERS.iter().enumerate() {
                if let Ok(l) = ask(member, WINDOW) {
                    let (new, after) = fresh(&l, &seen[i]);
                    seen[i] = after;
                    round.push(new.into_iter().filter(|e| passes(e)).collect());
                }
            }
            for u in standing.round(&merged(round), chrono::Utc::now()) {
                say(&u, &standing.rows);
            }
        }
    }

    if !follow {
        let members: Vec<Value> = MEMBERS.iter().map(|m| json!({ "family": m, "answered": !silent.iter().any(|(s, _)| s == m), "why": silent.iter().find(|(s, _)| s == m).map(|(_, w)| w.clone()) })).collect();
        let v = json!({ "events": shown.iter().map(Event::json).collect::<Vec<_>>(), "members": members });
        let text = if shown.is_empty() { "no event".to_string() } else { shown.iter().map(Event::line).collect::<Vec<_>>().join("\n") };
        vift_lib_core::report(output, &v, &text);
        return Ok(true);
    }

    // the stream: what is there now, the oldest first, then every new event as it comes
    let print = |e: &Event| {
        if output == "json" {
            println!("{}", e.json());
        } else {
            println!("{}", e.line());
        }
    };
    for e in shown.iter().rev() {
        print(e);
    }
    let mut seen: Vec<Seen> = lists.iter().map(|l| fresh(l, &Seen::default()).1).collect();
    let until = stay.map(|d| Instant::now() + d);
    loop {
        let left = until.map(|u| u.saturating_duration_since(Instant::now()));
        if left.is_some_and(|l| l.is_zero()) {
            return Ok(true);
        }
        std::thread::sleep(left.map_or(PAUSE, |l| l.min(PAUSE)));
        let mut round: Vec<Vec<Event>> = Vec::new();
        for (i, member) in MEMBERS.iter().enumerate() {
            // a member that stops answering is passed over for the round: its events come when it answers again
            if let Ok(l) = ask(member, WINDOW) {
                let (new, after) = fresh(&l, &seen[i]);
                seen[i] = after;
                round.push(new.into_iter().filter(|e| passes(e)).collect());
            }
        }
        for e in merged(round).iter().rev() {
            print(e);
        }
        use std::io::Write;
        let _ = std::io::stdout().flush();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev(member: &'static str, at: &str, command: &str, target: &str) -> Event {
        Event { member, row: json!({ "at": at, "command": command, "target": target, "outcome": "ok", "detail": "", "user": "bs29" }) }
    }

    // tests: events
    #[test]
    fn both_members_events_stand_in_one_order_of_time_each_with_its_member() {
        let vv = vec![ev("vvft", "2026-12-12T10:00:05Z", "stop vm", "qemu:///session/web"), ev("vvft", "2026-12-12T10:00:01Z", "start vm", "qemu:///session/web")];
        let vc = vec![ev("vcft", "2026-12-12T10:00:05Z", "stop container", "podman:///user/db"), ev("vcft", "2026-12-12T10:00:03Z", "start container", "podman:///user/db")];
        let all = merged(vec![vv, vc]);
        assert_eq!(all.iter().map(|e| (e.member, e.cell("command"))).collect::<Vec<_>>(), [("vvft", "stop vm".to_string()), ("vcft", "stop container".to_string()), ("vcft", "start container".to_string()), ("vvft", "start vm".to_string())]);
        assert_eq!(all[0].json()["member"], "vvft");
        assert!(all[1].line().starts_with("2026-12-12T10:00:05Z  vcft  ok          stop container  podman:///user/db"), "{}", all[1].line());
    }

    #[test]
    fn a_host_lets_through_its_platforms_events_and_the_uris_that_name_it() {
        let host = Host { name: "kvm1".into(), address: "root@kvm1.example:22".into(), connections: vec!["kvm1-podman".into()], ..Host::default() };
        let platforms = [json!({ "uri": "podman:///user", "name": "kvm1-podman", "node": "" }), json!({ "uri": "pve://pve1:8006", "name": "pve1", "node": "" })];
        let on = OnHost::new(host, &platforms);
        assert!(on.passes("podman:///user/web"), "a container of the host's engine, found by the connection's name");
        assert!(on.passes("podman:///user"));
        assert!(!on.passes("podman:///username/web"), "another engine whose URI only begins alike");
        assert!(on.passes("libvirt+ssh://kvm1/system/web01"), "the URI names the host");
        assert!(on.passes("libvirt+ssh://admin@kvm1.example/system"), "the URI names its address");
        assert!(!on.passes("pve://pve1:8006/101"));
        assert!(!on.passes(""));
    }

    #[test]
    fn a_follow_round_shows_only_what_came_since_also_within_the_same_second() {
        let a = ev("vvft", "2026-12-12T10:00:01Z", "start vm", "x");
        let b = ev("vvft", "2026-12-12T10:00:05Z", "stop vm", "x");
        let (new, seen) = fresh(&[b.clone(), a.clone()], &Seen::default());
        assert_eq!(new.len(), 2);
        assert_eq!(seen, Seen { at: "2026-12-12T10:00:05Z".into(), count: 1 });
        // nothing came
        let (new, seen) = fresh(&[b.clone(), a.clone()], &seen);
        assert!(new.is_empty());
        // one more in the same second, one in a later one
        let c = ev("vvft", "2026-12-12T10:00:05Z", "delete vm", "x");
        let (new, seen) = fresh(&[c.clone(), b.clone(), a.clone()], &seen);
        assert_eq!(new, std::slice::from_ref(&c));
        assert_eq!(seen.count, 2);
        let d = ev("vvft", "2026-12-12T10:00:09Z", "create vm", "y");
        let (new, seen) = fresh(&[d.clone(), c, b, a], &seen);
        assert_eq!(new, [d]);
        assert_eq!(seen, Seen { at: "2026-12-12T10:00:09Z".into(), count: 1 });
        // an empty record shows nothing and stays empty
        assert_eq!(fresh(&[], &Seen::default()), (vec![], Seen::default()));
    }

    #[test]
    fn the_limit_and_the_duration_are_read_or_refused() {
        assert_eq!(limit_of(""), Ok(100));
        assert_eq!(limit_of("7"), Ok(7));
        assert!(limit_of("0").is_err() && limit_of("many").is_err());
        assert_eq!(duration_of(""), Ok(None));
        assert_eq!(duration_of("30s"), Ok(Some(Duration::from_secs(30))));
        assert_eq!(duration_of("5m"), Ok(Some(Duration::from_secs(300))));
        assert_eq!(duration_of("4"), Ok(Some(Duration::from_secs(4))));
        assert!(duration_of("0s").is_err() && duration_of("soon").is_err() && duration_of("5d").is_err());
    }
}
