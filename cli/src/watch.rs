//! `aoex vift watch events` — EVERY PLATFORM'S AND ENGINE'S OWN EVENTS
//! FOLLOWED AT ONCE (a standing command).
//!
//! What happens at a platform without AO — a VM that crashed, a container
//! that ended, the host gone — is heard by the member that owns the
//! platform: `aoex vvft watch events --platform <uri>` follows a VM
//! platform, `aoex vcft watch events --engine <uri>` a container engine,
//! and each writes what it hears into its own event record. The suite
//! starts one such watcher per platform and engine the inventory lists (of
//! one host with `--host`), so that the suite's stream (`aoex vift events`,
//! `--source platform`) holds what the platforms themselves said.
//!
//! A platform whose member does not follow it — the member says so (an API
//! platform's event log that is not read, an engine without a stream) — is
//! named with the member's reason and is not followed; the others are. The
//! command ends when every watcher has ended (`--duration`, or when it is
//! stopped: the watchers end with it). It exits 0 when at least one
//! platform was followed.

use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use clap::ArgMatches;
use serde_json::{json, Value};

use crate::{events, hosts};

/// One watcher: the member's standing command for one platform or engine.
#[derive(Debug, Clone, PartialEq)]
pub struct Watcher {
    pub member: &'static str,
    pub uri: String,
    pub name: String,
    /// the words after `aoex`
    pub call: Vec<String>,
}

/// The watchers of these platforms: a VM platform is vvft's, a container
/// engine vcft's; a row without a URI is none.
pub fn plan(platforms: &[Value], on: Option<&events::OnHost>, duration: &str) -> Vec<Watcher> {
    let mut out: Vec<Watcher> = Vec::new();
    for p in platforms {
        let uri = p["uri"].as_str().unwrap_or("").to_string();
        if uri.is_empty() || on.is_some_and(|o| !o.passes(&uri)) || out.iter().any(|w| w.uri == uri) {
            continue;
        }
        let (member, flag) = if p["kind"].as_str() == Some("container") { ("vcft", "--engine") } else { ("vvft", "--platform") };
        let mut call: Vec<String> = [member, "watch", "events", flag, uri.as_str()].iter().map(|s| s.to_string()).collect();
        if !duration.trim().is_empty() {
            call.extend(["--duration".to_string(), duration.trim().to_string()]);
        }
        out.push(Watcher { member, name: p["name"].as_str().unwrap_or("").to_string(), uri, call });
    }
    out
}

/// A watcher started: it ends with this command (Linux: the kernel tells it
/// when its parent is gone; a stop from the keyboard reaches it as it reaches us).
fn start(via: &[String], w: &Watcher) -> Result<Child, String> {
    let (prog, pre) = via.split_first().ok_or("no program")?;
    let mut c = Command::new(prog);
    c.args(pre).args(&w.call).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped());
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::process::CommandExt;
        // SAFETY: prctl is async-signal-safe; nothing else runs between fork and exec
        unsafe {
            c.pre_exec(|| {
                libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
                Ok(())
            });
        }
    }
    c.spawn().map_err(|e| format!("{prog}: {e}"))
}

/// The last line a watcher said on stderr (its reason when it failed).
fn last_line(text: &str) -> String {
    text.lines().rev().map(str::trim).find(|l| !l.is_empty()).unwrap_or("no reason given").to_string()
}

fn switch(m: &ArgMatches, k: &str) -> bool {
    m.try_get_one::<bool>(k).ok().flatten().copied().unwrap_or(false)
}

/// `watch events`.
pub fn run(m: &ArgMatches, output: &str) -> Result<bool, String> {
    let duration = m.try_get_one::<String>("duration").ok().flatten().cloned().unwrap_or_default();
    events::duration_of(&duration)?;
    let on = events::filter(m)?;
    let platforms = hosts::platform_rows().map_err(|e| format!("the inventory does not list the platforms: {e}"))?;
    let watchers = plan(&platforms, on.as_ref(), &duration);
    if watchers.is_empty() {
        return Err(if on.is_some() { "the inventory lists no platform or engine on this host — `aoex vift list platforms` shows them".to_string() } else { "the inventory lists no platform or engine — `aoex vift list platforms` shows them".to_string() });
    }
    let row = |w: &Watcher| json!({ "member": w.member, "platform": w.uri, "name": w.name, "call": format!("aoex {}", w.call.join(" ")) });
    if switch(m, "dry-run") {
        let v = json!({ "dry_run": true, "watchers": watchers.iter().map(row).collect::<Vec<_>>() });
        let lines: Vec<String> = watchers.iter().map(|w| format!("would follow {}  ({})  aoex {}", w.uri, w.member, w.call.join(" "))).collect();
        vift_lib_core::report(output, &v, &format!("DRY RUN — nothing is followed\n{}", lines.join("\n")));
        return Ok(true);
    }
    let via = hosts::aoex();
    let text = output != "json";
    let mut running: Vec<(usize, Child, std::thread::JoinHandle<String>, std::time::Instant)> = Vec::new();
    let mut ended: Vec<Option<(bool, String)>> = vec![None; watchers.len()];
    for (i, w) in watchers.iter().enumerate() {
        match start(&via, w) {
            Ok(mut c) => {
                let mut err = c.stderr.take();
                let said = std::thread::spawn(move || {
                    let mut s = String::new();
                    if let Some(e) = err.as_mut() {
                        let _ = e.read_to_string(&mut s);
                    }
                    s
                });
                running.push((i, c, said, std::time::Instant::now()));
            }
            Err(e) => ended[i] = Some((false, e)),
        }
    }
    if text {
        for (i, w) in watchers.iter().enumerate() {
            match &ended[i] {
                Some((_, why)) => println!("not followed  {}  ({}) — {why}", w.uri, w.member),
                None => println!("following     {}  ({})", w.uri, w.member),
            }
        }
    }
    while !running.is_empty() {
        std::thread::sleep(Duration::from_millis(200));
        let mut still = Vec::new();
        for (i, mut c, said, since) in running {
            match c.try_wait() {
                Ok(None) => still.push((i, c, said, since)),
                Ok(Some(status)) => {
                    let said = said.join().unwrap_or_default();
                    let w = &watchers[i];
                    if status.success() {
                        ended[i] = Some((true, format!("followed for {}s", since.elapsed().as_secs())));
                        if text {
                            println!("ended         {}  ({})", w.uri, w.member);
                        }
                    } else {
                        let why = last_line(&said);
                        if text {
                            println!("not followed  {}  ({}) — {why}", w.uri, w.member);
                        }
                        ended[i] = Some((false, why));
                    }
                }
                Err(e) => ended[i] = Some((false, e.to_string())),
            }
            use std::io::Write;
            let _ = std::io::stdout().flush();
        }
        running = still;
    }
    let followed = ended.iter().filter(|e| e.as_ref().is_some_and(|(ok, _)| *ok)).count();
    let rows: Vec<Value> = watchers
        .iter()
        .zip(&ended)
        .map(|(w, e)| {
            let (ok, why) = e.clone().unwrap_or((false, String::new()));
            let mut v = row(w);
            v["followed"] = json!(ok);
            v[if ok { "ended" } else { "why" }] = json!(why);
            v
        })
        .collect();
    let v = json!({ "watchers": rows, "followed": followed, "not_followed": watchers.len() - followed });
    if text {
        println!("{followed} of {} platform(s) and engine(s) followed — `aoex vift events --source platform` shows what they said", watchers.len());
    } else {
        vift_lib_core::report(output, &v, "");
    }
    Ok(followed > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    // tests: watch events
    #[test]
    fn one_watcher_per_platform_and_engine_of_the_member_that_owns_it() {
        let platforms = [json!({ "uri": "libvirt+ssh://kvm1/system", "name": "kvm1-libvirt", "kind": "vm" }), json!({ "uri": "podman+ssh://kvm1/user", "name": "kvm1-podman", "kind": "container" }), json!({ "uri": "pve://pve1:8006", "name": "pve1", "kind": "vm" }), json!({ "uri": "", "name": "nameless" }), json!({ "uri": "pve://pve1:8006", "name": "again", "kind": "vm" })];
        let all = plan(&platforms, None, "8h");
        assert_eq!(all.iter().map(|w| (w.member, w.uri.as_str())).collect::<Vec<_>>(), [("vvft", "libvirt+ssh://kvm1/system"), ("vcft", "podman+ssh://kvm1/user"), ("vvft", "pve://pve1:8006")]);
        assert_eq!(all[0].call, ["vvft", "watch", "events", "--platform", "libvirt+ssh://kvm1/system", "--duration", "8h"]);
        assert_eq!(all[1].call, ["vcft", "watch", "events", "--engine", "podman+ssh://kvm1/user", "--duration", "8h"]);
        // without a duration the members' watchers stay until they are stopped
        assert_eq!(plan(&platforms, None, "")[2].call, ["vvft", "watch", "events", "--platform", "pve://pve1:8006"]);
        // one host's
        let on = events::OnHost::new(hosts::Host { name: "kvm1".into(), ..hosts::Host::default() }, &platforms);
        assert_eq!(plan(&platforms, Some(&on), "").iter().map(|w| w.name.as_str()).collect::<Vec<_>>(), ["kvm1-libvirt", "kvm1-podman"]);
        assert_eq!(last_line("one\n  VVFT1042E only libvirt is followed \n\n"), "VVFT1042E only libvirt is followed");
        assert_eq!(last_line(""), "no reason given");
    }
}
