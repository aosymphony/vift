//! The surface of `aoex vift` — every command, its help, its flags and the
//! phase that builds it (0 = built). The binary's clap tree, its man pages,
//! its CLI spec and its atomic cards are generated from this table.

use crate::{Cmd, Family, Flag, Member, Takes, OUTPUT};

const NAME: Flag = Flag { long: "name", value: "NAME", takes: Takes::Must, help: "the host's name — how the hosts under management call it (host:<name>)" };
const ADDRESS: Flag = Flag { long: "address", value: "ADDRESS", takes: Takes::One, help: "where the host is reached (a name, an ssh destination, an address)" };
const CONNECTION: Flag = Flag { long: "connection", value: "CONNECTION", takes: Takes::Many, help: "a connection of the host (a provider connection by name; secrets by reference only); repeatable" };
const LABEL: Flag = Flag { long: "label", value: "LABEL", takes: Takes::Many, help: "a label k=v (env=prod, site=fra1); repeatable" };
const FORCE: Flag = Flag { long: "force", value: "FORCE", takes: Takes::Switch, help: "also when the inventory still lists workloads on the host, or does not answer: the workloads stay where they run" };
const HOST: Flag = Flag { long: "host", value: "HOST", takes: Takes::One, help: "only this host (host:<name>); empty = every host" };
const TARGET: Flag = Flag { long: "target", value: "TARGET", takes: Takes::Must, help: "the platform or engine acted on — its endpoint URI (libvirt+ssh://kvm1/system, podman://kvm1)" };
const KIND: Flag = Flag { long: "kind", value: "KIND", takes: Takes::One, help: "only workloads of this kind: vm · container · a container engine's type (oci · system · sandbox · hpc · wasm); empty = every kind" };
const STATE: Flag = Flag { long: "state", value: "STATE", takes: Takes::One, help: "only workloads in this state (running, stopped, paused …); empty = every state" };
const OWNER: Flag = Flag { long: "owner", value: "OWNER", takes: Takes::One, help: "only the customer's workloads (customer) or AO's own (ao); empty = both" };
const FOLLOW: Flag = Flag { long: "follow", value: "FOLLOW", takes: Takes::Switch, help: "keep the stream open and print each event as it comes" };
const TEXT: Flag = Flag { long: "text", value: "TEXT", takes: Takes::Must, help: "words of a name, a label (name=value), an image, a port, a node or a state; each must be found" };
const TO: Flag = Flag { long: "to", value: "HOST", takes: Takes::One, help: "the host the VMs move to (host:<name>); empty = each to the host of its cluster with the most room" };
const DRY: Flag = Flag { long: "dry-run", value: "DRY_RUN", takes: Takes::Switch, help: "change nothing: say what would be done, the calls to the members and the state now" };
const CPUS: Flag = Flag { long: "cpus", value: "CPUS", takes: Takes::One, help: "the vCPUs the workload needs; empty = 1" };
const MEMORY: Flag = Flag { long: "memory", value: "MEMORY", takes: Takes::Must, help: "the memory the workload needs, with its unit (4GiB, 512MiB)" };
const PLACE_KIND: Flag = Flag { long: "kind", value: "KIND", takes: Takes::One, help: "vm · container — what is placed; empty = vm" };
const ESTATES: Flag = Flag { long: "estate", value: "ESTATE", takes: Takes::Many, help: "only this estate (its name, `list estates`); repeatable; empty = this one and every defined estate" };
const ESTATE_NAME: Flag = Flag { long: "name", value: "NAME", takes: Takes::Must, help: "the estate's name" };
const VIA: Flag = Flag { long: "via", value: "VIA", takes: Takes::Must, help: "how the estate's aoex is reached: the words that run it (`ssh aoops@ao11 aoex`, `/appl/ao/bin/aoex`)" };
const ESTATE_TEXT: Flag = Flag { long: "text", value: "TEXT", takes: Takes::Must, help: "words of a name, a label (name=value), an image, a port, a node or a state; each must be found" };

/// What the add-on is (the long help of its commands).
const ENTERPRISE_LONG: &str = "Comes with the add-on vift.enterprise (edition Enterprise); without it the command answers E501 not_in_edition.";

const DOC: Flag = Flag { long: "name", value: "NAME", takes: Takes::One, help: "one document by its name (architecture, commands …); empty = the list" };

const NEW_AT: Flag = Flag { long: "target", value: "TARGET", takes: Takes::Must, help: "where it is made and its name: <platform-uri>/<name> (libvirt+ssh://kvm1/system/web-01, podman:///user/web) — `aoex vift list platforms` names the platforms and engines" };
const DRY_RUN: Flag = Flag { long: "dry-run", value: "DRY_RUN", takes: Takes::One, help: "true: say what would be made, make nothing; empty = false" };

/// What `create vm` and `create container` are (their long help).
const CREATE_VM_LONG: &str = "The one entry for a new VM: the kind is the word vm, the platform its --target; the command is handed to `aoex vvft create vm` with every flag as given — the same parameters, checks, refusals and dry run (`aoex vvft create vm --help` names them all: CPUs, memory, sockets, disks and their settings, network cards and theirs, firmware, boot, the guest's first boot, CPU and memory shares, devices, start order). A container engine's --target is refused: `create container`.";
const CREATE_CT_LONG: &str = "The one entry for a new container: the kind is the word container, the engine its --target; the command is handed to `aoex vcft create container` with every flag as given — the same parameters, checks, refusals and dry run (`aoex vcft create container --help` names them all: image, command, CPUs, memory, mounts, ports, variables, user, DNS, devices and GPUs, capabilities, logging, stop signal). A VM platform's --target is refused: `create vm`.";

const CREATE_SUBS: &[Cmd] = &[
    Cmd { name: "vm", about: "Create a VM on a platform — handed to `aoex vvft create vm` with the same parameters", long: CREATE_VM_LONG, phase: 0, flags: &[NEW_AT, DRY_RUN, OUTPUT], subs: &[] },
    Cmd { name: "container", about: "Create a container on an engine — handed to `aoex vcft create container` with the same parameters", long: CREATE_CT_LONG, phase: 0, flags: &[NEW_AT, DRY_RUN, OUTPUT], subs: &[] },
];

const HOST_WRITE: &[Flag] = &[NAME, ADDRESS, CONNECTION, LABEL, OUTPUT];

/// What a host is (the long help of the host commands).
const HOST_LONG: &str = "A host is a machine under management — bare metal or itself a VM — with its connections and labels. One host commonly runs a hypervisor and an OCI engine at once; both members name it host:<name>. The host is an asset in uasm; vift holds its management binding.";

const ADD_SUBS: &[Cmd] = &[Cmd { name: "host", about: "Register a host under management: its address, its connections, its labels", long: HOST_LONG, phase: 0, flags: HOST_WRITE, subs: &[] }];

const LIST_SUBS: &[Cmd] = &[
    Cmd { name: "hosts", about: "List the hosts under management", long: HOST_LONG, phase: 0, flags: &[LABEL, OUTPUT], subs: &[] },
    Cmd { name: "platforms", about: "List every platform and engine on every host, of both members", long: "", phase: 0, flags: &[HOST, OUTPUT], subs: &[] },
    Cmd { name: "estates", about: "List the estates search and report reach, and the hosts drained or retired here", long: ENTERPRISE_LONG, phase: 0, flags: &[OUTPUT], subs: &[] },
];

const SHOW_SUBS: &[Cmd] = &[
    Cmd { name: "host", about: "One host: its connections, the platforms and engines on it, its labels", long: HOST_LONG, phase: 0, flags: &[NAME, OUTPUT], subs: &[] },
    Cmd { name: "platform", about: "One platform or engine: its provider, its connection, its state", long: "", phase: 0, flags: &[TARGET, OUTPUT], subs: &[] },
];

const UPDATE_SUBS: &[Cmd] = &[Cmd { name: "host", about: "Change a host's address, connections or labels", long: "", phase: 0, flags: HOST_WRITE, subs: &[] }];

const REMOVE_SUBS: &[Cmd] = &[Cmd { name: "host", about: "Take a host out of management (its workloads stay where they run)", long: "", phase: 0, flags: &[NAME, FORCE, OUTPUT], subs: &[] }];

const DRAIN_SUBS: &[Cmd] = &[Cmd {
    name: "host",
    about: "Empty a host: its VMs move to other hosts through vvft, what cannot move is listed with the reason, and it takes nothing new",
    long: "The VMs move as `aoex vvft evacuate host` moves them (live where the platform can) and the host is held in maintenance; a container is not moved — it is listed with its engine, for its owner or orchestrator to start elsewhere. The host stays draining until `retire host` or `undrain host`; `advise placement` never proposes it. Comes with the add-on vift.enterprise (edition Enterprise); without it the command answers E501 not_in_edition.",
    phase: 0,
    flags: &[NAME, TO, DRY, OUTPUT],
    subs: &[],
}];

const UNDRAIN_SUBS: &[Cmd] = &[Cmd { name: "host", about: "Take a drained host back: it takes workloads again", long: ENTERPRISE_LONG, phase: 0, flags: &[NAME, DRY, OUTPUT], subs: &[] }];

const RETIRE_SUBS: &[Cmd] = &[Cmd {
    name: "host",
    about: "Retire a drained host: refused while the inventory lists a workload on it; then it takes nothing new for good",
    long: ENTERPRISE_LONG,
    phase: 0,
    flags: &[NAME, DRY, OUTPUT],
    subs: &[],
}];

const ADVISE_SUBS: &[Cmd] = &[Cmd {
    name: "placement",
    about: "Where a new VM or container fits best: every host ranked, each with its reasons",
    long: "From the estate inventory's capacity (`aoex invt list capacity`): a host fits when its free vCPUs and memory hold the workload; the fitting hosts are ranked by the memory left after it, then the vCPUs; a draining or retired host, a host whose inventory is stale and a host that does not fit are listed with the reason. Comes with the add-on vift.enterprise (edition Enterprise); without it the command answers E501 not_in_edition.",
    phase: 0,
    flags: &[CPUS, MEMORY, PLACE_KIND, OUTPUT],
    subs: &[],
}];

const SEARCH_SUBS: &[Cmd] = &[Cmd { name: "estates", about: "Find VMs and containers in several estates at once, each row with its estate", long: ENTERPRISE_LONG, phase: 0, flags: &[ESTATE_TEXT, ESTATES, OUTPUT], subs: &[] }];

const REPORT_SUBS: &[Cmd] = &[Cmd { name: "estates", about: "Per estate and host: the VMs, the containers, the capacity given and free, the hosts draining or retired", long: ENTERPRISE_LONG, phase: 0, flags: &[ESTATES, OUTPUT], subs: &[] }];

const DEFINE_SUBS: &[Cmd] = &[Cmd { name: "estate", about: "Name another estate and how its aoex is reached, for search and report across estates", long: ENTERPRISE_LONG, phase: 0, flags: &[ESTATE_NAME, VIA, DRY, OUTPUT], subs: &[] }];

const DELETE_SUBS: &[Cmd] = &[Cmd { name: "estate", about: "Delete an estate: it is taken out of search and report across estates", long: ENTERPRISE_LONG, phase: 0, flags: &[ESTATE_NAME, DRY, OUTPUT], subs: &[] }];

const CHECK_SUBS: &[Cmd] = &[Cmd { name: "host", about: "Check that a host answers on each of its connections", long: "", phase: 0, flags: &[NAME, OUTPUT], subs: &[] }];

const MEMBERS: &[Member] = &[
    Member { code: "vvft", title: "FT VM virtualisation", discipline: "vm" },
    Member { code: "vcft", title: "FT Container virtualisation", discipline: "container" },
];

const COMMANDS: &[Cmd] = &[
    Cmd { name: "add", about: "Register a host under management — `add host`", long: "", phase: 0, flags: &[], subs: ADD_SUBS },
    Cmd { name: "list", about: "List the hosts under management, or the platforms and engines on them — `list hosts`, `list platforms`", long: "", phase: 0, flags: &[], subs: LIST_SUBS },
    Cmd { name: "create", about: "Create a VM or a container — `create vm`, `create container`: handed to vvft or vcft", long: "", phase: 0, flags: &[], subs: CREATE_SUBS },
    Cmd { name: "show", about: "Show one host, or one platform or engine — `show host`, `show platform`", long: "", phase: 0, flags: &[], subs: SHOW_SUBS },
    Cmd { name: "update", about: "Change a host — `update host`", long: "", phase: 0, flags: &[], subs: UPDATE_SUBS },
    Cmd { name: "remove", about: "Take a host out of management — `remove host`", long: "", phase: 0, flags: &[], subs: REMOVE_SUBS },
    Cmd {
        name: "inventory",
        about: "Every VM and container of the estate, in one list, filtered by host, label, kind, state and owner",
        long: "The VMs and containers of every platform and engine the estate inventory holds (aoex invt list workloads) in one listing: kind, name, state, host, platform, class and owner. `--host` keeps the workloads of one host, `--label` those that carry the label, `--kind` vm, container or a container engine's type (oci · system · sandbox · hpc · wasm), `--state` one state, `--owner` the customer's workloads (customer) or AO's own (ao: the classes infra and service).",
        phase: 0,
        flags: &[HOST, LABEL, KIND, STATE, OWNER, OUTPUT],
        subs: &[],
    },
    Cmd { name: "capacity", about: "CPU, memory and storage per node: what it has, what its VMs are given, what is free — VMs and containers together", long: "The estate inventory's view (aoex invt list capacity).", phase: 0, flags: &[HOST, OUTPUT], subs: &[] },
    Cmd { name: "events", about: "The merged live event stream of both members", long: "", phase: 1, flags: &[HOST, FOLLOW], subs: &[] },
    Cmd { name: "search", about: "Find VMs and containers by name, label, image, port or node, in one list", long: "The estate inventory's search (aoex invt list workloads).", phase: 0, flags: &[TEXT, OUTPUT], subs: SEARCH_SUBS },
    Cmd { name: "drain", about: "Empty a host before its maintenance or its end — `drain host`", long: "", phase: 0, flags: &[], subs: DRAIN_SUBS },
    Cmd { name: "undrain", about: "Take a drained host back — `undrain host`", long: "", phase: 0, flags: &[], subs: UNDRAIN_SUBS },
    Cmd { name: "retire", about: "Retire a drained host for good — `retire host`", long: "", phase: 0, flags: &[], subs: RETIRE_SUBS },
    Cmd { name: "advise", about: "Advice with its reasons — `advise placement`", long: "", phase: 0, flags: &[], subs: ADVISE_SUBS },
    Cmd { name: "report", about: "Reports over several estates — `report estates`", long: "", phase: 0, flags: &[], subs: REPORT_SUBS },
    Cmd { name: "define", about: "Name another estate — `define estate`", long: "", phase: 0, flags: &[], subs: DEFINE_SUBS },
    Cmd { name: "delete", about: "Delete an estate — `delete estate`", long: "", phase: 0, flags: &[], subs: DELETE_SUBS },
    Cmd { name: "members", about: "The members of the suite, their editions, and whether each is installed here", long: "", phase: 0, flags: &[OUTPUT], subs: &[] },
    Cmd { name: "info", about: "What vift is, and which of its commands are built", long: "", phase: 0, flags: &[OUTPUT], subs: &[] },
    Cmd { name: "docs", about: "The documents of vift, or one of them", long: "", phase: 0, flags: &[DOC, OUTPUT], subs: &[] },
    Cmd { name: "config", about: "The settings of vift and the value each has here", long: "", phase: 0, flags: &[OUTPUT], subs: &[] },
    Cmd {
        name: "check",
        about: "The self-test: the message catalogue, the settings and the command table agree",
        long: "",
        phase: 0,
        flags: &[OUTPUT],
        subs: CHECK_SUBS,
    },
];

/// The family vift.
pub static FAMILY: Family = Family {
    code: "vift",
    binary: "aoex-vift",
    title: "FT virtualisation",
    about: "AO Platform — the vift family CLI: the VM and container management suite — the hosts under management, the combined estate of VMs and containers, its members vvft and vcft",
    long_about: "The family executor: every `aoex vift <verb> …` resolves to this binary.\n\n\
        VIFT manages the customer's virtual machines and containers across the platforms they run on. \
        The suite holds what its members share — the hosts under management, the model and the endpoint URIs, \
        the combined estate view across VMs and containers, the capacity per host — and installs its members: \
        vvft (virtual machines) and vcft (OCI containers, system containers, sandboxed and HPC containers, Wasm modules, images, registries).",
    class: "suite (vm and container) · members vvft (vm), vcft (container)",
    suite: None,
    members: MEMBERS,
    community: "hosts, inventory, the combined estate view, events, the capacity read-out, the shared clients (Incus, Proxmox, OCI distribution)",
    enterprise: "host drain and retire across the members (drain | undrain | retire host), search and reporting over several estates (search | report estates, define | drop | list estates), placement advice with its reasons (advise placement)",
    commands: COMMANDS,
    catalog: include_str!("../../../specs/msgs/messages.yaml"),
    settings: include_str!("../../../specs/configs/settings.yaml"),
};

#[cfg(test)]
mod tests {
    use super::FAMILY;
    use crate::{command, config, docs, leaves, unbuilt, Cmd, Takes};

    fn leaf(path: &str) -> &'static Cmd {
        leaves(&FAMILY).into_iter().find(|(p, _)| p == path).unwrap_or_else(|| panic!("no command `{path}`")).1
    }

    fn flags(path: &str) -> Vec<(&'static str, Takes)> {
        leaf(path).flags.iter().map(|f| (f.long, f.takes)).collect()
    }

    /// A built command: on the surface with these flags, parsed by the tree
    /// with the call a user types, and never found as not built.
    fn built(path: &str, want: &[(&'static str, Takes)], call: &[&str]) {
        assert_eq!(leaf(path).phase, 0, "{path}: its phase");
        assert_eq!(flags(path), want, "{path}: its flags");
        let words: Vec<&str> = path.split(' ').collect();
        let argv: Vec<&str> = std::iter::once("aoex-vift").chain(words.iter().copied()).chain(call.iter().copied()).collect();
        command(&FAMILY).try_get_matches_from(&argv).unwrap_or_else(|e| panic!("{path}: {e}"));
        assert!(unbuilt(&FAMILY, &argv[1..]).is_none(), "{path}: found as not built");
        let bad: Vec<&str> = std::iter::once("aoex-vift").chain(words.iter().copied()).chain(["--no-such-flag", "x"]).collect();
        assert!(command(&FAMILY).try_get_matches_from(&bad).is_err(), "{path}: --no-such-flag accepted");
    }

    /// A command of phase P1: on the surface with these flags, parsed by the
    /// tree with the call a user types, and found as not built — in both
    /// syntax orders — before any of its musts could answer.
    fn planned(path: &str, want: &[(&'static str, Takes)], call: &[&str]) {
        assert_eq!(leaf(path).phase, 1, "{path}: its phase");
        assert_eq!(flags(path), want, "{path}: its flags");
        let words: Vec<&str> = path.split(' ').collect();
        let argv: Vec<&str> = std::iter::once("aoex-vift").chain(words.iter().copied()).chain(call.iter().copied()).collect();
        command(&FAMILY).try_get_matches_from(&argv).unwrap_or_else(|e| panic!("{path}: {e}"));
        let (found, c) = unbuilt(&FAMILY, &argv[1..]).unwrap_or_else(|| panic!("{path}: not found as unbuilt"));
        assert_eq!((found.as_str(), c.phase), (path, 1));
        // the other order, and without its musts: still the refusal's
        let mut rev = words.clone();
        rev.reverse();
        assert_eq!(unbuilt(&FAMILY, &rev).map(|(p, _)| p).as_deref(), Some(path), "{path}: the other order");
        // a flag the command does not take is a usage error of the parser
        let bad: Vec<&str> = std::iter::once("aoex-vift").chain(words.iter().copied()).chain(["--no-such-flag", "x"]).collect();
        assert!(command(&FAMILY).try_get_matches_from(&bad).is_err(), "{path}: --no-such-flag accepted");
    }

    const HOST_WRITE: &[(&str, Takes)] = &[("name", Takes::Must), ("address", Takes::One), ("connection", Takes::Many), ("label", Takes::Many), ("output", Takes::One)];

    #[test]
    fn add_host_takes_the_name_address_connections_and_labels() {
        built("add host", HOST_WRITE, &["--name", "kvm1", "--address", "kvm1.example", "--connection", "a", "--connection", "b", "--label", "env=prod", "--label", "site=fra1"]);
    }

    #[test]
    fn update_host_takes_what_add_host_takes() {
        built("update host", HOST_WRITE, &["--name", "kvm1", "--address", "kvm1b.example"]);
    }

    #[test]
    fn remove_host_takes_the_name_and_force() {
        built("remove host", &[("name", Takes::Must), ("force", Takes::Switch), ("output", Takes::One)], &["--name", "kvm1", "--force"]);
    }

    #[test]
    fn show_host_takes_the_name() {
        built("show host", &[("name", Takes::Must), ("output", Takes::One)], &["--name", "kvm1", "--output", "json"]);
    }

    #[test]
    fn check_host_takes_the_name_and_is_not_the_self_test() {
        built("check host", &[("name", Takes::Must), ("output", Takes::One)], &["--name", "kvm1"]);
        // `check` alone is the built self-test
        assert_eq!(leaf("check").phase, 0);
        assert!(unbuilt(&FAMILY, &["check"]).is_none() && unbuilt(&FAMILY, &["check", "--output", "json"]).is_none());
    }

    #[test]
    fn list_hosts_filters_by_label() {
        built("list hosts", &[("label", Takes::Many), ("output", Takes::One)], &["--label", "env=prod"]);
    }

    #[test]
    fn list_platforms_filters_by_host() {
        built("list platforms", &[("host", Takes::One), ("output", Takes::One)], &["--host", "host:kvm1"]);
    }

    #[test]
    fn show_platform_takes_the_target_endpoint() {
        built("show platform", &[("target", Takes::Must), ("output", Takes::One)], &["--target", "libvirt+ssh://kvm1/system"]);
    }

    #[test]
    fn inventory_filters_by_host_label_kind_state_and_owner() {
        built(
            "inventory",
            &[("host", Takes::One), ("label", Takes::Many), ("kind", Takes::One), ("state", Takes::One), ("owner", Takes::One), ("output", Takes::One)],
            &["--host", "host:kvm1", "--kind", "vm", "--state", "running", "--owner", "customer", "--label", "env=prod"],
        );
    }

    #[test]
    fn events_follow_is_a_switch_and_the_stream_has_no_output_format() {
        planned("events", &[("host", Takes::One), ("follow", Takes::Switch)], &["--host", "host:kvm1", "--follow"]);
    }

    // tests: search, capacity
    #[test]
    fn search_needs_its_text_and_capacity_takes_a_host() {
        assert_eq!(flags("search"), [("text", Takes::Must), ("output", Takes::One)]);
        assert_eq!(flags("capacity"), [("host", Takes::One), ("output", Takes::One)]);
    }

    #[test]
    fn the_built_commands() {
        let built: Vec<String> = leaves(&FAMILY).into_iter().filter(|(_, c)| c.phase == 0).map(|(p, _)| p).collect();
        assert_eq!(
            built,
            [
                "add host", "list hosts", "list platforms", "list estates", "create vm", "create container", "show host", "show platform", "update host", "remove host", "inventory", "capacity", "search", "search estates", "drain host", "undrain host", "retire host",
                "advise placement", "report estates", "define estate", "delete estate", "members", "info", "docs", "config", "check", "check host"
            ]
        );
        // the one command still to build: the merged event stream
        assert_eq!(leaves(&FAMILY).into_iter().filter(|(_, c)| c.phase > 0).map(|(p, _)| p).collect::<Vec<_>>(), ["events"]);
        for b in &built {
            assert!(unbuilt(&FAMILY, &[b.as_str()]).is_none(), "{b}");
        }
    }

    #[test]
    fn docs_lists_the_documents_and_refuses_one_that_is_not_there() {
        assert_eq!(flags("docs"), [("name", Takes::One), ("output", Takes::One)]);
        // the checkout's docs/md: the list, one document, and a name that is none
        assert!(docs(&FAMILY, None, "json"));
        assert!(docs(&FAMILY, Some(""), "json"), "an empty name is the list");
        assert!(docs(&FAMILY, Some("architecture"), "text"));
        assert!(docs(&FAMILY, Some("architecture.md"), "text"), "the file name is the document too");
        assert!(!docs(&FAMILY, Some("no-such-document"), "json"));
    }

    #[test]
    fn config_reads_every_setting_of_the_catalogue() {
        assert_eq!(flags("config"), [("output", Takes::One)]);
        assert!(config(&FAMILY, "json"));
        let doc: serde_yaml::Value = serde_yaml::from_str(FAMILY.settings).unwrap();
        let keys: Vec<&str> = doc["settings"].as_sequence().unwrap().iter().filter_map(|s| s["key"].as_str()).collect();
        assert!(keys.contains(&"vift.runs.wl-launch") && keys.contains(&"vift.runs.wl-fast"), "{keys:?}");
        assert!(keys.iter().all(|k| k.starts_with("vift.")), "{keys:?}");
    }
}
