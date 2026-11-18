//! The surface of `aoex vift` — every command, its help, its flags and the
//! phase that builds it (0 = built). The binary's clap tree, its man pages,
//! its CLI spec and its atomic cards are generated from this table.

use crate::{Cmd, Family, Flag, Member, Takes, OUTPUT};

const NAME: Flag = Flag { long: "name", value: "NAME", takes: Takes::One, help: "the host's name — how the hosts under management call it (host:<name>)" };
const ADDRESS: Flag = Flag { long: "address", value: "ADDRESS", takes: Takes::One, help: "where the host is reached (a name, an ssh destination, an address)" };
const CONNECTION: Flag = Flag { long: "connection", value: "CONNECTION", takes: Takes::Many, help: "a connection of the host (a provider connection by name; secrets by reference only); repeatable" };
const LABEL: Flag = Flag { long: "label", value: "LABEL", takes: Takes::Many, help: "a label k=v (env=prod, site=fra1); repeatable" };
const FORCE: Flag = Flag { long: "force", value: "FORCE", takes: Takes::Switch, help: "also when the host still runs managed workloads (needs an approval)" };
const HOST: Flag = Flag { long: "host", value: "HOST", takes: Takes::One, help: "only this host (host:<name>); empty = every host" };
const TARGET: Flag = Flag { long: "target", value: "TARGET", takes: Takes::One, help: "the platform or engine acted on — its endpoint URI (libvirt+ssh://kvm1/system, podman://kvm1)" };
const KIND: Flag = Flag { long: "kind", value: "KIND", takes: Takes::One, help: "only workloads of this kind: vm · oci · system · sandbox · hpc · wasm; empty = every kind" };
const STATE: Flag = Flag { long: "state", value: "STATE", takes: Takes::One, help: "only workloads in this state (running, stopped, paused …); empty = every state" };
const OWNER: Flag = Flag { long: "owner", value: "OWNER", takes: Takes::One, help: "only the customer's workloads (customer) or AO's own (ao); empty = both" };
const FOLLOW: Flag = Flag { long: "follow", value: "FOLLOW", takes: Takes::Switch, help: "keep the stream open and print each event as it comes" };
const TEXT: Flag = Flag { long: "text", value: "TEXT", takes: Takes::One, help: "what to look for — a name, a label, an image or an address" };
const DOC: Flag = Flag { long: "name", value: "NAME", takes: Takes::One, help: "one document by its name (architecture, commands …); empty = the list" };

const HOST_WRITE: &[Flag] = &[NAME, ADDRESS, CONNECTION, LABEL, OUTPUT];

const HOST_SUBS: &[Cmd] = &[
    Cmd { name: "add", about: "Register a host under management: its address, its connections, its labels", long: "", phase: 1, flags: HOST_WRITE, subs: &[] },
    Cmd { name: "list", about: "List the hosts under management", long: "", phase: 1, flags: &[LABEL, OUTPUT], subs: &[] },
    Cmd { name: "show", about: "One host: its connections, the platforms and engines on it, its labels", long: "", phase: 1, flags: &[NAME, OUTPUT], subs: &[] },
    Cmd { name: "update", about: "Change a host's address, connections or labels", long: "", phase: 1, flags: HOST_WRITE, subs: &[] },
    Cmd { name: "remove", about: "Take a host out of management (its workloads stay where they run)", long: "", phase: 1, flags: &[NAME, FORCE, OUTPUT], subs: &[] },
    Cmd { name: "check", about: "Check that a host answers on each of its connections", long: "", phase: 1, flags: &[NAME, OUTPUT], subs: &[] },
];

const PLATFORM_SUBS: &[Cmd] = &[
    Cmd { name: "list", about: "List every platform and engine on every host, of both members", long: "", phase: 1, flags: &[HOST, OUTPUT], subs: &[] },
    Cmd { name: "show", about: "One platform or engine: its provider, its connection, its state", long: "", phase: 1, flags: &[TARGET, OUTPUT], subs: &[] },
];

const MEMBERS: &[Member] = &[
    Member { code: "vvft", title: "fault-tolerant virtualisation of VMs", discipline: "vm" },
    Member { code: "vcft", title: "fault-tolerant virtualisation of containers", discipline: "container" },
];

const COMMANDS: &[Cmd] = &[
    Cmd {
        name: "host",
        about: "The hosts under management: add, list, show, update, remove, check",
        long: "A host is a machine under management — bare metal or itself a VM — with its connections and labels. One host commonly runs a hypervisor and an OCI engine at once; both members name it host:<name>. The host is an asset in uasm; vift holds its management binding.",
        phase: 0,
        flags: &[],
        subs: HOST_SUBS,
    },
    Cmd {
        name: "platform",
        about: "The platforms and engines on the hosts, both members' (read-only)",
        long: "",
        phase: 0,
        flags: &[],
        subs: PLATFORM_SUBS,
    },
    Cmd {
        name: "inventory",
        about: "Every VM and container on the registered platforms, live",
        long: "The VMs, OCI containers, system containers, sandboxed containers, HPC instances and Wasm modules of every registered platform in one listing: name, kind, host, platform, state, resources, owner and the asset id in uasm. `--kind` filters the listing.",
        phase: 1,
        flags: &[HOST, LABEL, KIND, STATE, OWNER, OUTPUT],
        subs: &[],
    },
    Cmd { name: "capacity", about: "Used and available CPU, memory and storage per host, VMs and containers together", long: "", phase: 1, flags: &[HOST, OUTPUT], subs: &[] },
    Cmd { name: "events", about: "The merged live event stream of both members", long: "", phase: 1, flags: &[HOST, FOLLOW], subs: &[] },
    Cmd { name: "search", about: "Find a VM or container by name, label, image or address across both members", long: "", phase: 1, flags: &[TEXT, OUTPUT], subs: &[] },
    Cmd { name: "members", about: "The members of the suite, their editions, and whether each is installed here", long: "", phase: 0, flags: &[OUTPUT], subs: &[] },
    Cmd { name: "info", about: "What vift is, and which of its commands are built", long: "", phase: 0, flags: &[OUTPUT], subs: &[] },
    Cmd { name: "docs", about: "The documents of vift, or one of them", long: "", phase: 0, flags: &[DOC, OUTPUT], subs: &[] },
    Cmd { name: "config", about: "The settings of vift and the value each has here", long: "", phase: 0, flags: &[OUTPUT], subs: &[] },
    Cmd { name: "check", about: "The self-test: the message catalogue, the settings and the command table agree", long: "", phase: 0, flags: &[OUTPUT], subs: &[] },
];

/// The family vift.
pub static FAMILY: Family = Family {
    code: "vift",
    binary: "aoex-vift",
    title: "fault-tolerant virtualisation suite",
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
    enterprise: "host drain and retire across the members, search and reporting beyond one estate, placement advice",
    commands: COMMANDS,
    catalog: include_str!("../../../specs/msgs/messages.yaml"),
    settings: include_str!("../../../specs/configs/settings.yaml"),
};
