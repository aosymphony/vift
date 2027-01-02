//! # aoex-vift — the VM and container management suite
//!
//! The command of the suite vift. Its surface is the table in
//! `vift-lib-core` (`surface.rs`): every command with its help, flags and
//! the phase that builds it.
//!
//! - built: the hosts under management (`add | update | remove | list | show
//!   | check host`), `list platforms`, `show platform`, `inventory`,
//!   `capacity` — the own nodes and the hosts reached only over a platform's
//!   API (module [`hosts`]); `search` (the estate inventory's, family
//!   estm), `events` (both members' events in one stream, module
//!   [`events`]), `members`, `info`, `docs`, `config`, `check`; `set | get
//!   policy` (the fleet's parameter policies, ao-clap) and `serve` (the
//!   family's REST API, ao-clap `command_spec::rest`);
//! - a command of a later phase answers "not built yet (phase Pn)" (message
//!   VIFT1001E) and exits 2 — nothing is done; the table has none now.

use std::path::Path;
use std::process::ExitCode;

pub mod correlate;
pub mod events;
pub mod hosts;
pub mod onboard;
pub mod pools;
pub mod apply;
pub mod rights;
pub mod store;
pub mod watch;

use clap::{Arg, ArgMatches, Command};
use serde_json::json;
use vift_lib_core::{self as core, surface::FAMILY};

/// The message the suite's own verb emits.
const MSG_MEMBERS: u16 = 1010;
const MSG_NO_INVENTORY: u16 = 1011;

/// THE PARSER over the table: the clap tree is built from the command
/// table, so the shared parser (policy, empty values, the access gate)
/// takes it like any derived one.
struct Cli(ArgMatches);

/// The parser: the table with the generators (the add-on parses its tests with it).
pub fn tree() -> Command {
    core::command(&FAMILY)
        .subcommand(Command::new("gen-man").hide(true).about("Write the man pages").arg(Arg::new("out").long("out").default_value("cli/man")))
        .subcommand(Command::new("gen-specs-cli").hide(true).about("Write the CLI surface spec").arg(Arg::new("out").long("out").default_value("specs/run/cli/cli.yaml")))
}

impl clap::CommandFactory for Cli {
    fn command() -> Command {
        tree()
    }
    fn command_for_update() -> Command {
        tree()
    }
}

impl clap::FromArgMatches for Cli {
    fn from_arg_matches(m: &ArgMatches) -> Result<Self, clap::Error> {
        Ok(Cli(m.clone()))
    }
    fn update_from_arg_matches(&mut self, m: &ArgMatches) -> Result<(), clap::Error> {
        self.0 = m.clone();
        Ok(())
    }
}

impl clap::Parser for Cli {}

/// THE FAMILY'S REST API (`aoex vift serve [--listen ADDR]`, ao-ao
/// docs/md/rest-api.md): the activities of the command spec over HTTP.
fn rest_family() -> command_spec::router::Family {
    command_spec::router::Family {
        name: "vift",
        env_prefix: "VIFT",
        share_dir: "ao-vift",
        spec_path: "specs/run/cli/cli.yaml",
        routable_verbs: &[],
        workflow_verbs: &[],
        mode_defaults: &[],
        compiled_verbs: &[],
        restart_verbs: &[],
        idempotent_verbs: &[],
        surface: &[],
        source_wf_dir: Some(concat!(env!("CARGO_MANIFEST_DIR"), "/../specs/run/wf")),
        inline_flag: None,
    }
}

/// THE READS whose verb is no read (the dry-run registry's `class: read`
/// records of vift, ao-ao specs/catalogs/dry-run.yaml): under the dry
/// run's latch they run — never reported as not run.
const READS: &[&str] = &["capacity", "config", "docs", "advise placement"];

/// THE COMMANDS OF THE ADD-ON vift.enterprise: in the table in every
/// edition, run by what the add-on's binary registers ([`main_with`]);
/// without it each answers E501 not_in_edition.
pub const ENTERPRISE: &[&str] = &["drain host", "undrain host", "retire host", "advise placement", "balance hosts", "create placement-rule", "delete placement-rule", "list placement-rules", "check placement", "search estates", "report estates", "define estate", "delete estate", "list estates"];

/// What a command of the add-on answers: its JSON and its text.
#[derive(Debug)]
pub struct Answer {
    pub json: serde_json::Value,
    pub text: String,
    /// false: it did what it says, and that is no success (exit 1)
    pub ok: bool,
}

/// What the add-on registers: the command's path and its parsed flags.
pub type Handler = fn(&str, &ArgMatches) -> Result<Answer, String>;

static HANDLER: std::sync::OnceLock<Handler> = std::sync::OnceLock::new();

/// The refusal without the add-on.
pub fn not_in_edition(path: &str) -> String {
    format!("E501 not_in_edition: `{path}` comes with the closed source add-on vift.enterprise, which is not installed here")
}

/// A command of the add-on: its answer printed, or the refusal.
fn enterprise(path: &str, m: &ArgMatches) -> bool {
    let r = match HANDLER.get() {
        Some(h) => h(path, m),
        None => Err(not_in_edition(path)),
    };
    match r {
        Ok(a) => {
            if output(m) == "json" {
                println!("{}", serde_json::to_string_pretty(&a.json).unwrap_or_default());
            } else {
                println!("{}", a.text);
            }
            a.ok
        }
        Err(e) => {
            eprintln!("aoex vift {path}: {e}");
            false
        }
    }
}

/// FOUR EYES: emptying, retiring or balancing hosts of which one is labelled
/// `env=prod` in the register changes a production system — it runs with an
/// approval only. A dry run changes nothing and needs none.
pub fn needs_approval(argv: &[String], hosts: &[hosts::Host]) -> bool {
    // a switch is set bare or with `true`; a card hands `--dry-run false`
    let set = |flag: &str| {
        let eq = format!("{flag}=true");
        argv.iter().enumerate().any(|(i, a)| *a == eq || (a == flag && argv.get(i + 1).is_none_or(|v| v == "true" || v.starts_with('-'))))
    };
    // given twice, a real run wins: it asks
    let off = argv.iter().any(|a| a == "--dry-run=false") || argv.windows(2).any(|w| w[0] == "--dry-run" && w[1] == "false");
    if (set("--dry-run") && !off) || argv.iter().any(|a| a == "-h" || a == "--help") {
        return false;
    }
    // the command's words wherever they stand, in either order
    let is = |a: &str, b: &str| argv.windows(2).any(|w| (w[0] == a && w[1] == b) || (w[0] == b && w[1] == a));
    let given = |flag: &str| -> Vec<String> {
        let eq = format!("{flag}=");
        let vals = argv.iter().enumerate().filter_map(|(i, a)| if a == flag { argv.get(i + 1).cloned() } else { a.strip_prefix(&eq).map(str::to_string) });
        vals.flat_map(|v| v.split(',').map(|x| x.trim().trim_start_matches("host:").to_string()).collect::<Vec<_>>()).filter(|v| !v.is_empty()).collect()
    };
    let named = if is("drain", "host") || is("retire", "host") {
        given("--name")
    } else if is("balance", "hosts") {
        given("--host")
    } else {
        return false;
    };
    let all = named.is_empty();
    hosts.iter().any(|h| (all || named.contains(&h.name)) && h.labels.get("env").is_some_and(|v| v == "prod"))
}

/// The add-on's binary: its commands registered, then [`main`].
pub fn main_with(h: Handler) -> ExitCode {
    let _ = HANDLER.set(h);
    main()
}

// ── renamed commands: begin (scripts/build/rename-command.py) ──
/// THE RENAMED COMMANDS: old words → the words of today (one word per meaning — the fleet's rule, op/ao
/// docs/md/commands.md "The command groups"). An old name runs as an alias for one release and says the new
/// one; the call is rewritten before the parser, the policy pass and an approval read it. A command of one
/// word has "" as its second word.
const RENAMED_COMMANDS: &[(&[&str; 2], &[&str; 2])] = &[
    (&["drop", "estate"], &["delete", "estate"]),
];

/// The call with a renamed command's old words replaced by today's — the command first, or after `run` /
/// `help`, in either syntax order (object first also in its plural: `partners get`) — and the two names
/// (old, new); `None` when the call uses no old name.
fn renamed(argv: &[String]) -> Option<(Vec<String>, String, String)> {
    let at = usize::from(matches!(argv.first().map(String::as_str), Some("run" | "help")));
    let a = argv.get(at)?.as_str();
    let b = argv.get(at + 1).map(String::as_str).unwrap_or("");
    let object = |word: &str, object: &str| word == object || word.strip_suffix('s') == Some(object);
    let two = RENAMED_COMMANDS.iter().find(|(old, _)| !old[1].is_empty() && ((old[0] == a && old[1] == b) || (old[0] == b && object(a, old[1]))));
    let (old, new, n) = match two {
        Some((old, new)) => (old, new, 2),
        None => RENAMED_COMMANDS.iter().find(|(old, _)| old[1].is_empty() && old[0] == a).map(|(old, new)| (old, new, 1))?,
    };
    let words = |w: &[&str; 2]| w.iter().filter(|x| !x.is_empty()).map(|x| x.to_string()).collect::<Vec<_>>();
    let mut out = argv[..at].to_vec();
    out.extend(words(new));
    out.extend_from_slice(&argv[at + n..]);
    Some((out, words(old).join(" "), words(new).join(" ")))
}

/// A renamed command's old name runs as its words of today: this binary again with the call rewritten,
/// after one line that names the new command.
fn run_renamed() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if let Some((now, old, new)) = renamed(&argv) {
        use std::os::unix::process::CommandExt;
        eprintln!("vift: `{old}` is `aoex vift {new}` now — the old name is an alias for this release only");
        let e = match std::env::current_exe() {
            Ok(exe) => std::process::Command::new(exe).args(&now).exec().to_string(),
            Err(e) => e.to_string(),
        };
        eprintln!("vift: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod renamed_tests {
    use super::{renamed, RENAMED_COMMANDS};

    fn a(words: &[&str]) -> Vec<String> {
        words.iter().filter(|w| !w.is_empty()).map(|w| w.to_string()).collect()
    }

    #[test]
    fn a_renamed_commands_old_name_runs_as_the_new_one() {
        for (old, new) in RENAMED_COMMANDS {
            let (now, was, is) = renamed(&a(&[old[0], old[1], "--flag", "v"])).unwrap();
            assert_eq!(now, a(&[new[0], new[1], "--flag", "v"]));
            assert_eq!((was, is), (a(&old[..]).join(" "), a(&new[..]).join(" ")));
            assert_eq!(renamed(&a(&["run", old[0], old[1]])).unwrap().0, a(&["run", new[0], new[1]]));
            assert_eq!(renamed(&a(&["help", old[0], old[1]])).unwrap().0, a(&["help", new[0], new[1]]));
            if !old[1].is_empty() {
                assert_eq!(renamed(&a(&[old[1], old[0], "--flag", "v"])).unwrap().0, a(&[new[0], new[1], "--flag", "v"]));
                assert_eq!(renamed(&a(&[&format!("{}s", old[1]), old[0]])).unwrap().0, a(&[new[0], new[1]]));
            }
            assert!(renamed(&a(&[new[0], new[1]])).is_none(), "the new name is no old name: {new:?}");
        }
        assert!(renamed(&[]).is_none());
        assert!(renamed(&a(&["get", "policy"])).is_none());
    }
}
// ── renamed commands: end ──

/// The binary's main (src/bin.rs).
pub fn main() -> ExitCode {
    // a renamed command's old name: the call rewritten, this binary run again (RENAMED_COMMANDS)
    run_renamed();
    // the release this binary was built from: `--version`, `info`, the GUI
    command_spec::release_main!();
    // the reads whose verb is no read run under the dry run's latch (READS)
    command_spec::dry_run::declare_reads(READS);
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.first().map(String::as_str) == Some(command_spec::rest::SERVE_VERB) {
        return match command_spec::rest::server::serve_main(&rest_family(), &argv[1..], command_spec::rest::server::Options::default()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("{e}");
                ExitCode::from(1)
            }
        };
    }
    // A NEW VM OR CONTAINER: handed to its member with every flag as given
    if let Some(code) = create(&argv) {
        return code;
    }
    // A COMMAND NOT BUILT YET says so before anything else (no workload
    // hand-over for a call that does nothing); its --help still shows it
    if !argv.iter().any(|a| a == "-h" || a == "--help") {
        if let Some((path, c)) = core::unbuilt(&FAMILY, &argv) {
            core::refuse_unbuilt(&FAMILY, &path, c);
        }
    }
    // THE COMMAND LINE IS CHECKED with what each operation needs (its
    // permission, module rights; four eyes for the add-on's commands on a
    // production host) — here, with the command as vift's own parser reads
    // it; the shared parser's own check then has nothing left to do
    let four_eyes = HANDLER.get().is_some() && needs_approval(&argv, &hosts::read().unwrap_or_default());
    let card = |words: &[String], _: &[String]| Some(rights::card(words, four_eyes));
    command_spec::access::gate_shaped("vift", &card, &command_spec::command_path::ClapShape(&tree()));
    let cli = command_spec::clap_bridge::parse_nested_help::<Cli>();
    if run(&cli.0) {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

/// The schemes of the container engines, and of the VM platforms.
const ENGINES: &[&str] = &["podman", "docker", "kubernetes", "k8s", "incus", "lxc", "containerd"];
const PLATFORMS: &[&str] = &["libvirt", "qemu", "hyperv", "firecracker", "cloud-hypervisor", "vsphere", "proxmox", "nutanix", "ovirt", "opennebula", "xen", "kubevirt", "harvester"];

/// The member a new object of this kind is made by: (its code, its words),
/// or why the target is not one for it.
pub fn handover(kind: &str, target: &str) -> Result<(&'static str, &'static str), String> {
    let scheme = target.split("://").next().unwrap_or("").split('+').next().unwrap_or("");
    match kind {
        "vm" if ENGINES.contains(&scheme) => Err(format!("{target} is a container engine: `aoex vift create container`")),
        "container" if PLATFORMS.contains(&scheme) => Err(format!("{target} is a VM platform: `aoex vift create vm`")),
        "vm" => Ok(("vvft", "vm")),
        "container" => Ok(("vcft", "container")),
        _ => Err(format!("{kind}: vm or container")),
    }
}

/// A flag's value in a call (`--x v` or `--x=v`) and the call without it.
fn take(argv: &[String], flag: &str) -> (Option<String>, Vec<String>) {
    let (mut value, mut rest, mut i) = (None, Vec::new(), 0);
    let eq = format!("{flag}=");
    while i < argv.len() {
        if argv[i] == flag {
            value = argv.get(i + 1).cloned().or(Some(String::new()));
            i += 2;
            continue;
        }
        if let Some(v) = argv[i].strip_prefix(&eq) {
            value = Some(v.to_string());
        } else {
            rest.push(argv[i].clone());
        }
        i += 1;
    }
    (value, rest)
}

/// WHERE A NEW VM OR CONTAINER IS MADE, from its flags: `create vm --platform
/// <uri> --name <name>`, `create container --container <engine-uri>/<name>`;
/// (`<uri>/<name>`, the other flags). The former `--target <uri>/<name>` is
/// read for this release, with the shared warning (former.yaml `by-hand`).
pub fn placed(kind: &str, argv: &[String]) -> Result<(String, Vec<String>), String> {
    let (old, argv) = take(argv, "--target");
    let old = old.map(|t| t.trim().trim_end_matches('/').to_string()).filter(|t| !t.is_empty());
    if kind == "container" {
        let (new, rest) = take(&argv, "--container");
        return match (new.map(|t| t.trim().to_string()).filter(|t| !t.is_empty()), old) {
            (Some(t), _) => Ok((t, rest)),
            (None, Some(t)) => {
                command_spec::former::warn(&format!("aoex vift create container --target {t}"), &format!("aoex vift create container --container {t}")); // former-form: keep
                Ok((t, rest))
            }
            (None, None) => Err("--container: where it is made and its name, <engine-uri>/<name> — `aoex vift list platforms` names the engines".into()),
        };
    }
    let (platform, argv) = take(&argv, "--platform");
    let (name, rest) = take(&argv, "--name");
    let given = |v: Option<String>| v.map(|t| t.trim().trim_end_matches('/').to_string()).filter(|t| !t.is_empty());
    match (given(platform), given(name), old) {
        (Some(p), Some(n), _) => Ok((format!("{p}/{n}"), rest)),
        (None, None, Some(t)) => {
            let (p, n) = t.rsplit_once('/').filter(|(p, n)| !n.is_empty() && p.contains("://") && !p.ends_with(':') && !p.ends_with("//")).ok_or_else(|| format!("--target {t}: <platform-uri>/<name> — write --platform <platform-uri> --name <name>"))?;
            command_spec::former::warn(&format!("aoex vift create vm --target {t}"), &format!("aoex vift create vm --platform {p} --name {n}")); // former-form: keep
            Ok((t.clone(), rest))
        }
        (None, _, _) => Err("--platform: the platform it is made on, its endpoint URI — `aoex vift list platforms` names the platforms".into()),
        (Some(_), None, _) => Err("--name: the VM's name".into()),
    }
}

/// `create vm|container …`: the kind and the platform asked, then the call
/// handed to vvft or vcft as it was given — its output and exit are theirs.
fn create(argv: &[String]) -> Option<ExitCode> {
    if argv.first().map(String::as_str) != Some("create") || argv.iter().any(|a| a == "-h" || a == "--help") {
        return None;
    }
    let kind = argv.get(1)?.as_str();
    if !["vm", "container"].contains(&kind) {
        return None;
    }
    let (target, rest) = match placed(kind, &argv[2..]) {
        Ok(p) => p,
        Err(why) => {
            eprintln!("aoex vift create {kind}: {why}");
            return Some(ExitCode::from(2));
        }
    };
    let (member, object) = match handover(kind, &target) {
        Ok(m) => m,
        Err(why) => {
            eprintln!("aoex vift create {kind}: {target}: {why}");
            return Some(ExitCode::from(2));
        }
    };
    // THE PLACEMENT RULES ARE ASKED FIRST (the add-on): a must rule that
    // forbids the new workload on its platform's host refuses it — nothing
    // is handed over; a should rule is said and the call goes on
    if let Some(h) = HANDLER.get() {
        match would_hold(*h, kind, &target) {
            Ok(said) => said.iter().for_each(|l| eprintln!("aoex vift create {kind}: {l}")),
            Err(why) => {
                eprintln!("aoex vift create {kind}: {why}");
                return Some(ExitCode::from(1));
            }
        }
    }
    // the member names the new object by its own word: <platform-uri>/<name> (vvft --vm, vcft --container)
    let mut a = vec![member.to_string(), "create".into(), object.into(), format!("--{object}"), target];
    a.extend(rest);
    let status = std::process::Command::new(fndn_prim::call::program_of("ao")).args(&a).status();
    Some(match status {
        Ok(s) => ExitCode::from(s.code().unwrap_or(1).clamp(0, 255) as u8),
        Err(e) => {
            eprintln!("aoex vift create {kind}: `aoex {member}` could not be started: {e}");
            ExitCode::from(1)
        }
    })
}

/// The host a new workload would run on: the register's host that holds
/// its platform (by a connection, its name or its address), else the host
/// the platform's URI names; empty where it names none (`podman:///user`).
pub fn host_of_platform(platform: &str, registered: &[hosts::Host], platforms: &[serde_json::Value]) -> String {
    let row = platforms.iter().find(|p| p["uri"].as_str() == Some(platform));
    let at = hosts::host_part(platform);
    for h in registered {
        let address = hosts::host_part(&h.address);
        if row.is_some_and(|p| hosts::on_host(p, h)) || (!at.is_empty() && (at == h.name || (!address.is_empty() && at == address))) {
            return h.name.clone();
        }
    }
    row.and_then(|p| p["node"].as_str()).filter(|n| !n.is_empty()).map(str::to_string).unwrap_or(at)
}

/// WOULD THE NEW WORKLOAD HOLD THE PLACEMENT RULES where it is made: the
/// add-on's `check placement --workload … --host …`. Ok: what the should
/// rules say against it (the call goes on); Err: a must rule forbids it.
/// A platform whose host is not known is not judged — no rule names it.
fn would_hold(h: Handler, kind: &str, target: &str) -> Result<Vec<String>, String> {
    let Some((platform, name)) = target.rsplit_once('/').filter(|(p, n)| !n.is_empty() && p.contains("://")) else {
        return Ok(Vec::new());
    };
    let host = host_of_platform(platform, &hosts::read().unwrap_or_default(), &hosts::platform_rows().unwrap_or_default());
    if host.is_empty() {
        return Ok(Vec::new());
    }
    let argv = ["aoex-vift", "check", "placement", "--workload", name, "--kind", kind, "--host", host.as_str()];
    let m = tree().try_get_matches_from(argv).map_err(|e| format!("the placement rules could not be asked: {e}"))?;
    let (path, sm) = chosen(&m);
    let a = h(&path, sm).map_err(|e| format!("the placement rules could not be asked: {e}"))?;
    let words = |k: &str| a.json[k].as_array().into_iter().flatten().filter_map(|x| x.as_str()).map(str::to_string).collect::<Vec<_>>();
    if !a.ok {
        return Err(format!("{name} may not be made on host:{host} — {} — `aoex vift advise placement --name {name}` ranks the hosts where it may run", words("must").join("; ")));
    }
    Ok(words("should").into_iter().map(|w| format!("{name} on host:{host}: {w} (a should rule — it is made)")).collect())
}

fn output(m: &ArgMatches) -> String {
    m.try_get_one::<String>("output").ok().flatten().cloned().unwrap_or_else(|| "text".into())
}

/// The path of the subcommands a call chose (`add host`).
fn chosen(m: &ArgMatches) -> (String, &ArgMatches) {
    let mut path = Vec::new();
    let mut cur = m;
    while let Some((name, sub)) = cur.subcommand() {
        path.push(name.to_string());
        cur = sub;
    }
    (path.join(" "), cur)
}

fn run(m: &ArgMatches) -> bool {
    let (path, sm) = chosen(m);
    if ENTERPRISE.contains(&path.as_str()) {
        return enterprise(&path, sm);
    }
    // the hosts under management, the platforms on them, the combined inventory
    if let Some(r) = hosts::run(&path, sm) {
        return match r {
            Ok(done) => {
                core::report(&output(sm), &done.json, &done.text);
                done.ok
            }
            Err(e) => {
                eprintln!("aoex vift {path}: {e}");
                false
            }
        };
    }
    if let Some(r) = pools::run(&path, sm) {
        return match r {
            Ok(done) => {
                core::report(&output(sm), &done.json, &done.text);
                done.ok
            }
            Err(e) => {
                eprintln!("aoex vift {path}: {e}");
                false
            }
        };
    }
    match path.as_str() {
        "members" => members(&output(sm)),
        "events" => match events::run(sm, &output(sm)) {
            Ok(ok) => ok,
            Err(e) => {
                eprintln!("aoex vift events: {e}");
                false
            }
        },
        "watch events" => match watch::run(sm, &output(sm)) {
            Ok(ok) => ok,
            Err(e) => {
                eprintln!("aoex vift watch events: {e}");
                false
            }
        },
        "create vm" => {
            eprintln!("aoex vift {path}: --platform and --name: the platform it is made on and its name");
            false
        }
        "create container" => {
            eprintln!("aoex vift {path}: --container: where it is made and its name, <engine-uri>/<name>");
            false
        }
        "search" => inventory("workloads", "--text", sm.get_one::<String>("text").map_or("", |t| t), &output(sm)),
        "info" => {
            core::info(&FAMILY, command_spec::release::get().unwrap_or(env!("AO_RELEASE")), &output(sm));
            true
        }
        "docs" => core::docs(&FAMILY, sm.get_one::<String>("name").map(String::as_str), &output(sm)),
        "config" => core::config(&FAMILY, &output(sm)),
        "check" => core::check(&FAMILY, &tree(), &output(sm)),
        "gen-man" => gen_man(Path::new(sm.get_one::<String>("out").map(String::as_str).unwrap_or("cli/man"))),
        "gen-specs-cli" => gen_specs_cli(Path::new(sm.get_one::<String>("out").map(String::as_str).unwrap_or("specs/run/cli/cli.yaml"))),
        other => match core::unbuilt(&FAMILY, &other.split(' ').collect::<Vec<_>>()) {
            Some((p, c)) => core::refuse_unbuilt(&FAMILY, &p, c),
            None => {
                eprintln!("aoex vift: {other}: no implementation");
                false
            }
        },
    }
}

/// Is a member installed here: its directory under $AO_HOME, else its
/// binary on the PATH.
fn installed(code: &str) -> Option<String> {
    if let Some(h) = fndn_prim::place::home_given(&|k| std::env::var(k).ok()) {
        let d = h.join(code);
        if d.join("bin").is_dir() || d.join("specs").is_dir() {
            return Some(d.display().to_string());
        }
    }
    let f = fndn_prim::place::Family::new(code).ok()?;
    fndn_prim::place::family_bin(&fndn_prim::place::Roots::now(), &f).ok().map(|p| p.display().to_string())
}

/// What the estate inventory lists (`aoex estm list …`): it owns the one list
/// of the VMs and containers.
fn inventory(list: &str, flag: &str, value: &str, output: &str) -> bool {
    let mut args = vec!["estm", "list", list];
    if !value.is_empty() {
        args.extend([flag, value]);
    }
    if output == "json" {
        args.extend(["--output", "json"]);
    }
    // the program that runs aoex here (a stand-in of it in tests, AO_VIFT_AOEX)
    let via = hosts::aoex();
    let Some((prog, pre)) = via.split_first() else {
        core::msg(&FAMILY, MSG_NO_INVENTORY, &[("reason", "no program runs aoex here")]);
        return false;
    };
    let done = fndn_prim::call::Call::program(prog).args(pre).args(args).run();
    match done.exit() {
        Some(e) => {
            eprint!("{}", e.stderr_text());
            print!("{}", e.stdout_text());
            e.success()
        }
        None => {
            core::msg(&FAMILY, MSG_NO_INVENTORY, &[("reason", &format!("{done:?}"))]);
            false
        }
    }
}

/// `members`: the suite's members, their editions, installed or not.
fn members(output: &str) -> bool {
    let rows: Vec<(&core::Member, Option<String>)> = FAMILY.members.iter().map(|m| (m, installed(m.code))).collect();
    let n = rows.iter().filter(|(_, i)| i.is_some()).count();
    let text = rows
        .iter()
        .map(|(m, i)| format!("{:<5} {:<22} {:<10} {}", m.code, m.title, m.discipline, i.as_deref().map(|p| format!("installed ({p})")).unwrap_or_else(|| "not installed".into())))
        .collect::<Vec<_>>()
        .join("\n");
    core::msg(&FAMILY, MSG_MEMBERS, &[("count", &rows.len().to_string()), ("installed", &n.to_string())]);
    let v = json!({
        "suite": FAMILY.code,
        "members": rows.iter().map(|(m, i)| json!({
            "family": m.code,
            "title": m.title,
            "discipline": m.discipline,
            "editions": ["community", format!("{}.enterprise", m.code)],
            "installed": i.is_some(),
            "where": i,
        })).collect::<Vec<_>>(),
    });
    core::report(output, &v, &text);
    true
}

// ── THE GENERATORS ─────────────────────────────────────────────────────

fn gen_man(out: &Path) -> bool {
    use clap::CommandFactory;
    fn write(cmd: &Command, name: &str, out: &Path) -> Result<usize, String> {
        let mut buf = Vec::new();
        clap_mangen::Man::new(cmd.clone().name(name.to_string())).render(&mut buf).map_err(|e| e.to_string())?;
        std::fs::write(out.join(format!("{name}.1")), buf).map_err(|e| e.to_string())?;
        let mut n = 1;
        for sub in cmd.get_subcommands().filter(|s| !s.is_hide_set() && s.get_name() != "help") {
            n += write(sub, &format!("{name}-{}", sub.get_name()), out)?;
        }
        Ok(n)
    }
    let r = std::fs::create_dir_all(out)
        .map_err(|e| e.to_string())
        .and_then(|_| write(&command_spec::clap_bridge::with_policy(Cli::command(), "vift"), "aoex-vift", out));
    match r {
        Ok(n) => {
            println!("wrote {n} man page(s) to {}", out.display());
            true
        }
        Err(e) => {
            eprintln!("aoex vift gen-man: {e}");
            false
        }
    }
}

fn gen_specs_cli(out: &Path) -> bool {
    use clap::CommandFactory;
    let cmd = command_spec::clap_bridge::with_policy(Cli::command(), "vift");
    let mut spec = command_spec::clap_bridge::dump(&cmd, "vift", "aoex-vift", false);
    rights::declare(&mut spec.commands.subcommands);
    let head = "\
# `vift` — CLI surface spec: the valid commands at every level (a
# level's children live under its `commands:` wrapper) and every
# parameter (help/type/default/env/possible values).
# Generated by the binary's gen-specs-cli verb from the live clap tree —
# the Rust source stays the single definition. Regenerate after any CLI
# surface change (like gen-man).
";
    let r = spec.to_spec_yaml().map_err(|e| e.to_string()).and_then(|yaml| {
        let yaml = command_spec::stamp_kind_markers(&yaml, &[], &[]);
        if let Some(parent) = out.parent().filter(|d| !d.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::write(out, format!("{head}{yaml}")).map_err(|e| e.to_string())
    });
    match r {
        Ok(()) => {
            println!("wrote {}", out.display());
            true
        }
        Err(e) => {
            eprintln!("aoex vift gen-specs-cli: {e}");
            false
        }
    }
}

#[cfg(test)]
mod tests {
    // tests: create vm, create container
    #[test]
    fn a_new_workloads_host_is_the_registers_or_the_uris() {
        let kvm1 = hosts::Host { name: "kvm1".into(), address: "root@kvm1.example".into(), connections: vec!["kvm1-podman".into()], ..hosts::Host::default() };
        let rows = [serde_json::json!({ "uri": "podman:///user", "name": "kvm1-podman", "node": "" }), serde_json::json!({ "uri": "pve://pve1:8006", "name": "pve1", "node": "pve-node-a" })];
        let reg = [kvm1];
        assert_eq!(host_of_platform("podman:///user", &reg, &rows), "kvm1", "by the host's connection");
        assert_eq!(host_of_platform("libvirt+ssh://kvm1.example/system", &reg, &rows), "kvm1", "by its address");
        assert_eq!(host_of_platform("libvirt+ssh://kvm2/system", &reg, &rows), "kvm2", "the host the URI names");
        assert_eq!(host_of_platform("pve://pve1:8006", &reg, &rows), "pve-node-a", "the inventory's node");
        assert_eq!(host_of_platform("podman:///system", &[], &[]), "", "no host named: not judged");
    }

    use super::*;

    // tests: create vm, create container
    #[test]
    fn a_new_object_goes_to_the_member_of_its_kind() {
        assert_eq!(handover("vm", "libvirt+ssh://kvm1/system/web"), Ok(("vvft", "vm")));
        assert_eq!(handover("container", "podman:///user/web"), Ok(("vcft", "container")));
        assert!(handover("vm", "podman:///user/web").unwrap_err().contains("create container"));
        assert!(handover("container", "hyperv://hv1/web").unwrap_err().contains("create vm"));
    }

    #[test]
    fn the_tree_with_the_generators_is_consistent() {
        tree().debug_assert();
    }

    #[test]
    fn the_suites_message_is_catalogued() {
        let cat = msgh_cat();
        assert!(cat.contains(&format!("\n  {MSG_MEMBERS}:\n")), "{MSG_MEMBERS}");
    }

    #[test]
    fn members_are_vvft_and_vcft_and_a_member_nowhere_is_not_installed() {
        assert_eq!(FAMILY.members.iter().map(|m| (m.code, m.discipline)).collect::<Vec<_>>(), [("vvft", "vm"), ("vcft", "container")]);
        // nothing of that name in AO_HOME or on PATH: not installed
        assert_eq!(installed("no-such-member-of-vift"), None);
        // the listing itself answers for both members
        assert!(members("json"));
        let m = tree().try_get_matches_from(["aoex-vift", "members", "--output", "json"]).unwrap();
        let (path, sm) = chosen(&m);
        assert_eq!((path.as_str(), output(sm).as_str()), ("members", "json"));
    }

    // tests: drain host, undrain host, retire host, advise placement, search estates, report estates, define estate, delete estate, list estates
    #[test]
    fn without_the_add_on_its_commands_are_refused_by_name() {
        for p in ENTERPRISE {
            let mut argv: Vec<&str> = vec!["aoex-vift"];
            argv.extend(p.split(' '));
            let must: &[&str] = match *p {
                "drain host" | "undrain host" | "retire host" => &["--name", "kvm1"],
                "advise placement" => &["--memory", "4GiB"],
                "search estates" => &["--text", "web"],
                "define estate" => &["--name", "b", "--via", "aoex"],
                "delete estate" | "delete placement-rule" => &["--name", "b"],
                "create placement-rule" => &["--name", "b", "--rule", "apart", "--workload", "web*"],
                _ => &[],
            };
            argv.extend(must);
            let m = tree().try_get_matches_from(&argv).unwrap_or_else(|e| panic!("{p}: {e}"));
            let (path, sm) = chosen(&m);
            assert_eq!(path, *p);
            assert!(!enterprise(&path, sm), "{p} is refused without the add-on");
        }
        assert!(not_in_edition("drain host").starts_with("E501 not_in_edition: `drain host` comes with the closed source add-on vift.enterprise"));
    }

    // tests: drain host, retire host, balance hosts
    #[test]
    fn a_production_host_is_emptied_with_four_eyes_only() {
        let host = |n: &str, env: &str| hosts::Host { name: n.into(), labels: [("env".to_string(), env.to_string())].into(), ..Default::default() };
        let reg = [host("kvm1", "prod"), host("kvm2", "test")];
        let asks = |line: &str| needs_approval(&line.split(' ').map(str::to_string).collect::<Vec<_>>(), &reg);
        assert!(asks("drain host --name host:kvm1"));
        assert!(asks("host drain --name=kvm1"));
        assert!(asks("run retire host --name kvm1"));
        assert!(asks("balance hosts"), "every host: one of them is production");
        assert!(asks("balance hosts --host kvm2,host:kvm1"));
        assert!(!asks("balance hosts --host kvm2"));
        assert!(!asks("drain host --name kvm2"));
        assert!(!asks("drain host --name kvm1 --dry-run true"), "a dry run changes nothing");
        assert!(!asks("drain host --dry-run true --name kvm1") && !asks("drain host --dry-run --name kvm1"));
        assert!(asks("drain host --name kvm1 --dry-run false") && asks("drain host --name kvm1 --dry-run=false"), "as a card hands it");
        assert!(asks("drain host --name kvm1 --dry-run --dry-run false") && asks("drain host --dry-run=true --name kvm1 --dry-run=false"), "given twice");
        assert!(asks("--policy none drain host --name kvm1"));
        assert!(asks("balance hosts --host  --dry-run false"), "an empty --host is every host");
        assert!(!asks("undrain host --name kvm1"));
        assert!(!asks("list hosts"));
    }

    fn msgh_cat() -> String {
        FAMILY.catalog.to_string()
    }
}

#[cfg(test)]
mod prim_roots_diff;
#[cfg(test)]
mod prim_place_diff;


/// THE FORMER FORMS (specs/run/cli/former.yaml, the shared layer
/// command_spec::former): an old call runs as its new form with a warning
/// until its release, then it is refused.
#[cfg(test)]
mod former_forms {
    use command_spec::former::{rewrite, Table};

    fn v(line: &str) -> Vec<String> {
        std::iter::once("aoex-vift").chain(line.split(' ')).map(str::to_string).collect()
    }

    // tests: former forms
    #[test]
    fn the_former_forms_run_with_a_warning_until_their_release() {
        let table = Table::from_yaml(include_str!("../../specs/run/cli/former.yaml")).unwrap();
        let tree = super::tree();
        let shape = command_spec::command_path::ClapShape(&tree);
        let now = |line: &str| rewrite(&v(line), "vift", Some(&table), &shape, Some("1.1.68"));
        // the object's former --target and a bare boolean: rewritten, each said
        let r = now("show platform --target libvirt+ssh://kvm1/system").unwrap(); // former-form: keep
        assert_eq!(r.argv, v("show platform --platform libvirt+ssh://kvm1/system"));
        assert!(r.warnings.iter().any(|w| w.contains("--target is an old form — write --platform (the old one is refused from v1.1.71)")), "{:?}", r.warnings);
        let r = now("events --follow --duration 5s").unwrap();
        assert_eq!(r.argv, v("events --follow true --duration 5s"));
        assert!(r.warnings.iter().any(|w| w.contains("--follow without a value is an old form — write --follow true")), "{:?}", r.warnings);
        // the new form: nothing to say
        assert!(now("show platform --platform libvirt+ssh://kvm1/system").unwrap().warnings.is_empty());
        // from its release on: refused, naming the new form
        let e = rewrite(&v("show platform --target libvirt+ssh://kvm1/system"), "vift", Some(&table), &shape, Some("1.1.71")).unwrap_err(); // former-form: keep
        assert!(e.contains("refused since v1.1.71") && e.contains("--platform"), "{e}");
    }
}
