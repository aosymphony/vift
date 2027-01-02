//! The surface of `aoex vift` — every command, its help, its flags and the
//! phase that builds it (0 = built). The binary's clap tree, its man pages,
//! its CLI spec and its atomic cards are generated from this table.

use crate::{Cmd, Family, Flag, Member, Takes, OUTPUT};

const NAME: Flag = Flag { long: "name", value: "NAME", takes: Takes::Must, help: "the host's name — how the hosts under management call it (host:<name>)" };
const ADDRESS: Flag = Flag { long: "address", value: "ADDRESS", takes: Takes::One, help: "where the host is reached (a name, an ssh destination, an address)" };
const CONNECTION: Flag = Flag { long: "connection", value: "CONNECTION", takes: Takes::Many, help: "a connection of the host (a provider connection by name; secrets by reference only); repeatable" };
const ASSET: Flag = Flag { long: "asset", value: "ASSET", takes: Takes::One, help: "the host's asset in asum: id:<hex>, code:<namespace>:<code> or serial:<maker>:<serial> — found by `aoex asum show`, kept by its id; another host's asset is refused; none (update) takes the binding away" };
const LABEL: Flag = Flag { long: "label", value: "LABEL", takes: Takes::Many, help: "a label k=v (env=prod, site=fra1); repeatable" };
const FORCE: Flag = Flag { long: "force", value: "FORCE", takes: Takes::Switch, help: "also when the inventory still lists workloads on the host, or does not answer: the workloads stay where they run" };
const HOST: Flag = Flag { long: "host", value: "HOST", takes: Takes::One, help: "only this host (host:<name>); empty = every host" };
const PLATFORM: Flag = Flag { long: "platform", value: "PLATFORM", takes: Takes::Must, help: "the platform or engine acted on — its endpoint URI (libvirt+ssh://kvm1/system, podman://kvm1)" };
const KIND: Flag = Flag { long: "kind", value: "KIND", takes: Takes::One, help: "only workloads of this kind: vm · container · a container engine's type (oci · system · sandbox · hpc · wasm); empty = every kind" };
const STATE: Flag = Flag { long: "state", value: "STATE", takes: Takes::One, help: "only workloads in this state (running, stopped, paused …); empty = every state" };
const OWNER: Flag = Flag { long: "owner", value: "OWNER", takes: Takes::One, help: "only the customer's workloads (customer) or AO's own (ao) — by the row's owner, by its class where it names none; empty = both" };
const FOLLOW: Flag = Flag { long: "follow", value: "FOLLOW", takes: Takes::Switch, help: "keep the stream open and print each event as it comes" };
const EVENTS_LIMIT: Flag = Flag { long: "limit", value: "LIMIT", takes: Takes::One, help: "at most this many events, the newest; empty = 100" };
const EVENTS_DURATION: Flag = Flag { long: "duration", value: "DURATION", takes: Takes::One, help: "with --follow true: how long the stream stays open (30s, 5m, 2h); empty = until it is stopped" };
/// What `capacity` is (its long help).
const CAPACITY_LONG: &str = "The estate inventory's view (`aoex estm list capacity`), one row per host. An own node of the estate is measured by its collection: free CPUs are all less the load of the last 15 minutes, free memory is what programs can still have, storage is libvirt's pools and the containers' file systems. A host a member reaches only over its platform's API (Proxmox VE, vSphere, Nutanix …) is listed too, marked `*` and with its platform in the column WHERE (`measured: false` in the JSON): what it has is what the platform says, free is what its running VMs are not given — nothing is measured there. These rows come from the inventory's hypervisor collector (the setting estm.collect.hypervisors) or an import of `aoex vvft list hosts`. --host: one host — an own node by its name, a host over an API by its name, by the address it is registered with (`add host --address`) or by the host its platform's URI names.";
const EVENTS_SOURCE: Flag = Flag { long: "source", value: "SOURCE", takes: Takes::One, help: "member: only the members' own operations; platform: only what the platforms and engines themselves said (heard by `watch events`); empty = both" };
const WATCH_DURATION: Flag = Flag { long: "duration", value: "DURATION", takes: Takes::One, help: "how long the platforms are followed (30s, 5m, 8h); empty = until the command is stopped" };
/// What `watch events` is (its long help).
const WATCH_EVENTS_LONG: &str = "A standing command: one watcher per platform and engine the inventory lists (aoex estm list platforms), of one host with --host — a VM platform is followed by `aoex vvft watch events --platform <uri>`, a container engine by `aoex vcft watch events --engine <uri>`; each member writes what the platform itself says (a VM that crashed, a container that ended, the platform lost) into its own event record, and tells the notifier what nobody asked for. `aoex vift events` then holds those events beside the members' own operations, marked `← platform` (`--source platform` shows them alone). A platform its member does not follow is named with the member's reason and is not followed; the others are. The command ends when every watcher has ended — after --duration, or when it is stopped: its watchers end with it. It exits 0 when at least one platform was followed. `aoex vift list platforms` shows the platforms and engines it would follow.";
const WATCH_SUBS: &[Cmd] = &[Cmd { name: "events", about: "Follow every platform's and engine's own events at once: one watcher of vvft or vcft per platform, into the suite's event stream", long: WATCH_EVENTS_LONG, phase: 0, flags: &[HOST, WATCH_DURATION, OUTPUT], subs: &[] }];
const CORRELATE: Flag = Flag { long: "correlate", value: "CORRELATE", takes: Takes::Switch, help: "the correlated events instead of the single ones: the same event repeated is one with its count, what fails on a lost platform or host stands under it" };
const CORR_RULES: Flag = Flag { long: "rules", value: "RULES", takes: Takes::One, help: "with --correlate true: a rules file of the correlator (`aoex crlt check rules` checks one); empty = the setting vift.events.correlation, else the shipped rules" };
const CORR_WINDOW: Flag = Flag { long: "window", value: "WINDOW", takes: Takes::One, help: "with --correlate true: how long events fold together, for every rule (90s, 10m, 1h); empty = each rule's own" };
const CORR_ID: Flag = Flag { long: "id", value: "ID", takes: Takes::One, help: "with --correlate true: one correlated event by its id, with every event in it; empty = all" };
const CORR_NOTIFY: Flag = Flag { long: "notify", value: "NOTIFY", takes: Takes::Switch, help: "with --correlate true: one notice per correlated event through the notifier ntfr (vift.events.correlated), not one per event" };
/// What `events` is (its long help).
const EVENTS_LONG: &str = "Each member keeps its own append-only record of events — every change it made or refused, who asked, how it ended, and what it heard of a platform it follows (`aoex vvft watch events`). The suite keeps none: it asks both (`aoex vvft list events`, `aoex vcft list events`), puts their events in one order of time and says of each which member it is. Without --follow: the newest --limit events, the newest first. With --follow: those events, the oldest first, then every new event as it comes — both members are asked again every two seconds — until the command is stopped or --duration is over. --host: only the events whose target is a platform or engine on that host (as `list platforms --host` finds them) or whose URI names the host or its address. A member that does not answer is named on stderr and in the JSON (members); the other's events are shown all the same; no member answering is a failure. An event a member heard at a platform or an engine (`aoex vift watch events` follows them all) is marked `← platform`, an operation of the member itself is not; --source member or --source platform shows the one kind alone, the JSON names it for every event (`source`). --output json: one document (events, members), with --follow one event per line. --correlate true: the events folded by the fleet's correlator (family crlt) — a refusal repeated within the window is one correlated event with its count, its first and its last time; what failed, was lost or stopped unexpectedly is one per asset, and the events of what depends on it (a VM or container on its platform, a platform on its host) stand under the root as its symptoms; an event no rule takes is shown as it is. The rules are a file (--rules, the setting vift.events.correlation, $AO_HOME/config/vift/correlation.yaml), else the shipped ones; --window sets every rule's window. --id shows one correlated event with every event in it. With --follow true the correlation stands over the stream: a line when a correlated event opens, when an event joins it and when its window has passed. --notify true tells the notifier once per correlated event — triggered when it opens, updated when an event joins, resolved when it closes — under one dedup key, whatever its members are.";
const TEXT: Flag = Flag { long: "text", value: "TEXT", takes: Takes::Must, help: "words of a name, a label (name=value), an image, a port, an address inside (a VM's, as its network's leases or the host's ARP table name it), a node or a state; each must be found" };
const TO: Flag = Flag { long: "to", value: "HOST", takes: Takes::One, help: "the one host everything moves to (host:<name>); empty = each to the host with the most room that the placement rules allow" };
const COPY_STORAGE: Flag = Flag { long: "copy-storage", value: "COPY_STORAGE", takes: Takes::Switch, help: "copy what lies on the host's own disks with the move: a VM's local disks, a container's volumes" };
const DISCARD_CHANGES: Flag = Flag { long: "discard-changes", value: "DISCARD_CHANGES", takes: Takes::Switch, help: "what a container wrote into its own layer may go (a move starts it from its image); without it such a container stays, its paths named" };
const STOPPED: Flag = Flag { long: "stopped", value: "STOPPED", takes: Takes::Switch, help: "the VMs and containers that do not run move too; without it they stay and are named" };
const BALANCE_HOST: Flag = Flag { long: "host", value: "HOST", takes: Takes::Many, help: "balance only these hosts among each other (host:<name>); repeatable; empty = every host that is in service" };
const BALANCE_KIND: Flag = Flag { long: "kind", value: "KIND", takes: Takes::Many, help: "what may move: vm · container · pod; repeatable; empty = vm (a VM moves live, a container is stopped and started)" };
const LIMIT: Flag = Flag { long: "limit", value: "LIMIT", takes: Takes::One, help: "at most this many moves in one run; empty = the setting vift.balance.limit (5)" };
const THRESHOLD: Flag = Flag { long: "threshold", value: "PERCENT", takes: Takes::One, help: "how far the most and the least loaded host may lie apart, in percent points; empty = the setting vift.balance.threshold (20)" };
const RULE_NAME: Flag = Flag { long: "name", value: "NAME", takes: Takes::Must, help: "the rule's name; a rule of that name is replaced" };
const RULE_KIND: Flag = Flag { long: "rule", value: "RULE", takes: Takes::Must, help: "apart (each on another host) · together (all on one host) · on (only on these hosts) · off (never on these hosts)" };
const RULE_WORKLOAD: Flag = Flag { long: "workload", value: "WORKLOAD", takes: Takes::Many, help: "a VM, container or pod by name (* stands for any characters) or by label (k=v); repeatable, one of them is enough" };
const RULE_HOST: Flag = Flag { long: "host", value: "HOST", takes: Takes::Many, help: "the hosts of --rule on and off (host:<name>); repeatable" };
const RULE_STRENGTH: Flag = Flag { long: "strength", value: "STRENGTH", takes: Takes::One, help: "must (no move breaks it) · should (kept where another host does); empty = must" };
const NEW_NAME: Flag = Flag { long: "name", value: "NAME", takes: Takes::One, help: "the new workload's name, for the placement rules about it; empty = no rule by name" };
const NEW_LABEL: Flag = Flag { long: "label", value: "LABEL", takes: Takes::Many, help: "a label the new workload will have (k=v), for the placement rules about it; repeatable" };
const DRY: Flag = Flag { long: "dry-run", value: "DRY_RUN", takes: Takes::Switch, help: "change nothing: say what would be done, the calls to the members and the state now" };
const CPUS: Flag = Flag { long: "cpus", value: "CPUS", takes: Takes::One, help: "the vCPUs the workload needs; empty = 1" };
const MEMORY: Flag = Flag { long: "memory", value: "MEMORY", takes: Takes::Must, help: "the memory the workload needs, with its unit (4GiB, 512MiB)" };
const PLACE_KIND: Flag = Flag { long: "kind", value: "KIND", takes: Takes::One, help: "vm · container — what is placed; empty = vm" };
const ESTATES: Flag = Flag { long: "estate", value: "ESTATE", takes: Takes::Many, help: "only this estate (its name, `list estates`); repeatable; empty = this one and every defined estate" };
const ESTATE_NAME: Flag = Flag { long: "name", value: "NAME", takes: Takes::Must, help: "the estate's name" };
const VIA: Flag = Flag { long: "via", value: "VIA", takes: Takes::Must, help: "how the estate's aoex is reached: the words that run it (`ssh aoops@ao11 aoex`, `/appl/ao/bin/aoex`)" };
const ESTATE_TEXT: Flag = Flag { long: "text", value: "TEXT", takes: Takes::Must, help: "words of a name, a label (name=value), an image, a port, a node or a state; each must be found" };

/// What the add-on is (the long help of its commands).
const ENTERPRISE_LONG: &str = "Comes with the closed source add-on vift.enterprise; without it the command answers E501 not_in_edition.";

const DOC: Flag = Flag { long: "name", value: "NAME", takes: Takes::One, help: "one document by its name (architecture, commands …); empty = the list" };

const NEW_PLATFORM: Flag = Flag { long: "platform", value: "PLATFORM", takes: Takes::Must, help: "the platform it is made on — its endpoint URI (libvirt+ssh://kvm1/system) — `aoex vift list platforms` names the platforms" };
const NEW_VM_NAME: Flag = Flag { long: "name", value: "NAME", takes: Takes::Must, help: "the VM's name (web-01)" };
const NEW_CONTAINER: Flag = Flag { long: "container", value: "CONTAINER", takes: Takes::Must, help: "where it is made and its name: <engine-uri>/<name> (podman:///user/web) — `aoex vift list platforms` names the engines" };
const DRY_RUN: Flag = Flag { long: "dry-run", value: "DRY_RUN", takes: Takes::One, help: "true: say what would be made, make nothing; empty = false" };

/// What `create vm` and `create container` are (their long help).
const CREATE_VM_LONG: &str = "The one entry for a new VM: the kind is the word vm, the platform its --platform, the VM its --name; the command is handed to `aoex vvft create vm` as --vm <platform-uri>/<name> with every other flag as given — the same parameters, checks, refusals and dry run (`aoex vvft create vm --help` names them all: CPUs, memory, sockets, disks and their settings, network cards and theirs, firmware, boot, the guest's first boot, CPU and memory shares, devices, start order). A container engine as --platform is refused: `create container`.";
const CREATE_CT_LONG: &str = "The one entry for a new container: the kind is the word container, the engine and the name its --container (<engine-uri>/<name>); the command is handed to `aoex vcft create container` with every flag as given — the same parameters, checks, refusals and dry run (`aoex vcft create container --help` names them all: image, command, CPUs, memory, mounts, ports, variables, user, DNS, devices and GPUs, capabilities, logging, stop signal). A VM platform in --container is refused: `create vm`.";

const CREATE_SUBS: &[Cmd] = &[
    Cmd { name: "vm", about: "Create a VM on a platform — handed to `aoex vvft create vm` with the same parameters", long: CREATE_VM_LONG, phase: 0, flags: &[NEW_PLATFORM, NEW_VM_NAME, DRY_RUN, OUTPUT], subs: &[] },
    Cmd { name: "placement-rule", about: "Say which workloads stay apart or together, or which hosts they run on or keep off", long: RULE_LONG, phase: 0, flags: &[RULE_NAME, RULE_KIND, RULE_WORKLOAD, RULE_HOST, RULE_STRENGTH, DRY, OUTPUT], subs: &[] },
    Cmd { name: "pool", about: "Make a resource pool: an organisation's share of the estate, with its limits", long: POOL_LONG, phase: 0, flags: &[POOL_NAME, POOL_ORG, POOL_PARENT, POOL_CPUS, POOL_MEMORY, POOL_STORAGE, POOL_VMS, POOL_CONTAINERS, OUTPUT], subs: &[] },
    Cmd { name: "container", about: "Create a container on an engine — handed to `aoex vcft create container` with the same parameters", long: CREATE_CT_LONG, phase: 0, flags: &[NEW_CONTAINER, DRY_RUN, OUTPUT], subs: &[] },
];

const HOST_WRITE: &[Flag] = &[NAME, ADDRESS, CONNECTION, ASSET, LABEL, OUTPUT];

/// What a host is (the long help of the host commands).
const HOST_LONG: &str = "A host is a machine under management — bare metal or itself a VM — with its connections and labels. One host commonly runs a hypervisor and an OCI engine at once; both members name it host:<name>. The host is an asset in asum; vift holds its management binding: --asset binds the host to its asum asset (by its id, code or serial; kept by its id), `show host` reads the asset's name, class and gaps from asum, `list hosts` shows the binding.";

const ONBOARD_PLATFORM: Flag = Flag { long: "platform", value: "PLATFORM", takes: Takes::Many, help: "a VM platform on the host — its endpoint URI (libvirt+ssh://kvm1/system, pve://pve1:8006): registered with vvft as <host>-<provider>, bound to the host and probed; repeatable" };
const ONBOARD_ENGINE: Flag = Flag { long: "engine", value: "ENGINE", takes: Takes::Many, help: "a container engine on the host — its endpoint URI (podman://kvm1): registered with vcft as <host>-<provider>, bound to the host and probed; repeatable" };
const ONBOARD_STEPS: Flag = Flag { long: "steps", value: "STEPS", takes: Takes::One, help: "some of the steps, with commas: register, check, discover, ingest, probe, monitor; empty = all, in this order" };
const ONBOARD_DRY: Flag = Flag { long: "dry-run", value: "DRY_RUN", takes: Takes::Switch, help: "change nothing: say every step and the command behind it" };
/// What `onboard host` is (its long help).
const ONBOARD_LONG: &str = "A host taken under management in one run — six steps in their order, each a command that exists on its own: register (aoex vift add host: the host enters the suite's register with its address, labels and asset; a host under management already is passed over), check (aoex vift check host: its address answers), discover (aoex disc discover connections ssh --apply true: what the host serves and talks to becomes assets of the discovery), ingest (aoex vvft add platform for every --platform, aoex vcft add engine for every --engine: they enter the estate inventory as <host>-<provider> and are bound to the host as its connections; one the inventory lists already keeps its row), probe (aoex vvft probe platform, aoex vcft probe engine: each must run) and monitor (aoex disc export moni: monitoring's asset register is written anew, the watch derives the host's checks). A step that fails ends the run with exit 1: the steps after it are named as not run, what was done stays done, and the same call can be given again. --steps runs some of the steps; a step with nothing to do (no address to discover over, no platform or engine named) is skipped and says so. --dry-run true runs nothing and lists every step with its commands.";
const ONBOARD_SUBS: &[Cmd] = &[Cmd { name: "host", about: "Take a host under management in one run: register, check, discover, ingest, probe, monitor", long: ONBOARD_LONG, phase: 0, flags: &[NAME, ADDRESS, CONNECTION, ASSET, LABEL, ONBOARD_PLATFORM, ONBOARD_ENGINE, ONBOARD_STEPS, ONBOARD_DRY, OUTPUT], subs: &[] }];
const APPLY_FILE: Flag = Flag { long: "file", value: "FILE", takes: Takes::Must, help: "the desired state, YAML: `workloads:`, a list; each a vm: or container: (its endpoint URI) with the flags of its create command as keys, label: as a map, and state: running, stopped or absent" };
const APPLY_LONG: &str = "The file names VMs and containers and how they should be; the members' own commands bring it about. A workload that is not there is made with every key of the file (the flags of aoex vvft create vm, aoex vcft create container; a list repeats the flag) and started where state: running. One that is there is held to its CPUs, memory, labels, a container's image and its state, and changed only where it differs (update, start, stop, resume). state: absent deletes it where it is there; a running workload is never deleted. Its parts — a VM's disks and network cards, a container's mounts, published ports and networks — are read back and what differs is said, never changed. The other keys are what a workload is made with and are not compared. A workload the file does not name is left alone. Every making, changing and deleting is asked of the member as a dry run first: one refused, and nothing is changed. A change that fails ends the run (exit 1); what was done stays, and the next run goes on from there. A second run with nothing to change changes nothing.";
const APPLY_SUBS: &[Cmd] = &[Cmd { name: "workloads", about: "Bring VMs and containers to the state a file describes: made, changed, started, stopped or deleted where they differ", long: APPLY_LONG, phase: 0, flags: &[APPLY_FILE, APPLY_DRY, OUTPUT], subs: &[] }];
const APPLY_DRY: Flag = Flag { long: "dry-run", value: "DRY_RUN", takes: Takes::Switch, help: "change nothing: say every difference and the command that would end it, each asked of its member as a dry run" };
const POOL_NAME: Flag = Flag { long: "name", value: "NAME", takes: Takes::Must, help: "the pool's name (letters, digits, - _ .); one name in the estate" };
const POOL_ORG: Flag = Flag { long: "organisation", value: "ORGANISATION", takes: Takes::Must, help: "whose pool it is: the organisation whose accounts see and use it" };
const POOL_PARENT: Flag = Flag { long: "parent", value: "POOL", takes: Takes::One, help: "the pool it lies in, of the same organisation: what it holds counts there too; empty = in none" };
const POOL_CPUS: Flag = Flag { long: "cpus", value: "CPUS", takes: Takes::One, help: "the vCPUs its workloads may have together; none = no limit; empty = as it is" };
const POOL_MEMORY: Flag = Flag { long: "memory", value: "MEMORY", takes: Takes::One, help: "the memory its workloads may have together, with its unit (64GiB); none = no limit; empty = as it is" };
const POOL_STORAGE: Flag = Flag { long: "storage", value: "STORAGE", takes: Takes::One, help: "the disks and volumes its workloads may have together, with their unit (2TiB); none = no limit; empty = as it is" };
const POOL_VMS: Flag = Flag { long: "vms", value: "VMS", takes: Takes::One, help: "how many VMs it may hold; none = no limit; empty = as it is" };
const POOL_CONTAINERS: Flag = Flag { long: "containers", value: "CONTAINERS", takes: Takes::One, help: "how many containers it may hold; none = no limit; empty = as it is" };
const SHARE_POOL: Flag = Flag { long: "pool", value: "POOL", takes: Takes::One, help: "the pool the share is taken of; empty = the pool the workload has a share of already (its share is changed), else none — refused where vift.pools.required is true" };
const SHARE_WORKLOAD: Flag = Flag { long: "workload", value: "WORKLOAD", takes: Takes::Must, help: "the VM's or container's URI (libvirt+ssh://kvm1/system/web-01, podman://kvm1/user/web)" };
const SHARE_KIND: Flag = Flag { long: "kind", value: "KIND", takes: Takes::One, help: "vm · container; empty = vm" };
const SHARE_CPUS: Flag = Flag { long: "cpus", value: "CPUS", takes: Takes::One, help: "the vCPUs it takes; empty = 0, or what its share has" };
const SHARE_MEMORY: Flag = Flag { long: "memory", value: "MEMORY", takes: Takes::One, help: "the memory it takes, with its unit (4GiB); empty = 0, or what its share has" };
const SHARE_STORAGE: Flag = Flag { long: "storage", value: "STORAGE", takes: Takes::One, help: "the disks or volumes it takes, with their unit (40GiB); empty = 0, or what its share has" };
const POOL_LONG: &str = "A resource pool is an organisation's share of the estate: the vCPUs, the memory, the storage and the number of VMs and containers its workloads may have together, on every platform and engine. A pool may lie in another (--parent): what it holds counts in every pool above it. An account sees and uses the pools of its own organisation; a pool of another is answered as one that is not there. The estate's accounts (vift.pools.estate-accounts) see and use every pool. A limit is never set below what the pool holds, and a pool that holds a share or another pool is not deleted.";
const SHARE_LONG: &str = "A share is what one VM or container takes of a pool. `reserve share` takes it before the workload is made — read, judged and written under one lock for the whole estate, so that two requests at the same moment never exceed a pool; a request above a limit of the pool or of a pool above it is refused by name and changes nothing. `confirm share` says the workload is there, `release share` gives the share back (after a delete, or a create that failed). A reservation never ends by itself: a create whose host was lost in the middle keeps its share, and `aoex vift check pools` names it. The members do all three for a workload whose label names a pool (`aoex vvft create vm --label pool=<name>`, `aoex vcft create container --label pool=<name>`). A workload that has a share and is reserved again changes its share (an update to another size).";
const RESERVE_SUBS: &[Cmd] = &[Cmd { name: "share", about: "Take a workload's share of a pool before it is made; refused above a limit, and then nothing is held", long: SHARE_LONG, phase: 0, flags: &[SHARE_POOL, SHARE_WORKLOAD, SHARE_KIND, SHARE_CPUS, SHARE_MEMORY, SHARE_STORAGE, OUTPUT], subs: &[] }];
const CONFIRM_SUBS: &[Cmd] = &[Cmd { name: "share", about: "Say that a workload with a reserved share is there: its share is held", long: SHARE_LONG, phase: 0, flags: &[SHARE_WORKLOAD, OUTPUT], subs: &[] }];
const RELEASE_SUBS: &[Cmd] = &[Cmd { name: "share", about: "Give a workload's share back to its pool", long: SHARE_LONG, phase: 0, flags: &[SHARE_WORKLOAD, OUTPUT], subs: &[] }];
const POOL_LIMITS: &[Flag] = &[POOL_NAME, POOL_CPUS, POOL_MEMORY, POOL_STORAGE, POOL_VMS, POOL_CONTAINERS, OUTPUT];
const ADD_SUBS: &[Cmd] = &[Cmd { name: "host", about: "Register a host under management: its address, its connections, its labels", long: HOST_LONG, phase: 0, flags: HOST_WRITE, subs: &[] }];

const LIST_SUBS: &[Cmd] = &[
    Cmd { name: "hosts", about: "List the hosts under management", long: HOST_LONG, phase: 0, flags: &[LABEL, OUTPUT], subs: &[] },
    Cmd { name: "platforms", about: "List every platform and engine on every host, of both members", long: "", phase: 0, flags: &[HOST, OUTPUT], subs: &[] },
    Cmd { name: "placement-rules", about: "List the placement rules", long: RULE_LONG, phase: 0, flags: &[OUTPUT], subs: &[] },
    Cmd { name: "pools", about: "List the resource pools the account sees, with what each holds of its limits", long: POOL_LONG, phase: 0, flags: &[OUTPUT], subs: &[] },
    Cmd { name: "estates", about: "List the estates search and report reach, and the hosts drained or retired here", long: ENTERPRISE_LONG, phase: 0, flags: &[OUTPUT], subs: &[] },
];

const SHOW_SUBS: &[Cmd] = &[
    Cmd { name: "host", about: "One host: its connections, the platforms and engines on it, its labels", long: HOST_LONG, phase: 0, flags: &[NAME, OUTPUT], subs: &[] },
    Cmd { name: "pool", about: "One resource pool: its limits, what it holds and is free, and every share", long: POOL_LONG, phase: 0, flags: &[POOL_NAME, OUTPUT], subs: &[] },
    Cmd { name: "platform", about: "One platform or engine: its provider, its connection, its state", long: "", phase: 0, flags: &[PLATFORM, OUTPUT], subs: &[] },
];

const UPDATE_SUBS: &[Cmd] = &[Cmd { name: "host", about: "Change a host's address, connections or labels", long: "", phase: 0, flags: HOST_WRITE, subs: &[] }, Cmd { name: "pool", about: "Change a resource pool's limits; never below what it holds", long: POOL_LONG, phase: 0, flags: POOL_LIMITS, subs: &[] }];

const REMOVE_SUBS: &[Cmd] = &[Cmd { name: "host", about: "Take a host out of management (its workloads stay where they run)", long: "", phase: 0, flags: &[NAME, FORCE, OUTPUT], subs: &[] }];

const DRAIN_SUBS: &[Cmd] = &[Cmd {
    name: "host",
    about: "Empty a host: its VMs, containers and pods move to other hosts, what cannot move is listed with the reason, and it takes nothing new",
    long: "The host is held first: vvft keeps it in maintenance, and no placement goes there. Then each workload that runs there moves, the largest first: a VM through `aoex vvft migrate vm` (live where the platform can), a container or a pod through `aoex vcft migrate container | pod` (made on the other host, stopped here, started there). It goes to the host with the most room that the placement rules allow and whose checks it passes; `--to` names the one host instead. A workload that passes on no host stays where it runs and is listed with every host's reason; so are AO's own, and those that do not run (`--stopped` moves them too). The host stays draining until `retire host` or `undrain host`. A host labelled env=prod is drained with an approval only. Comes with the closed source add-on vift.enterprise; without it the command answers E501 not_in_edition.",
    phase: 0,
    flags: &[NAME, TO, COPY_STORAGE, DISCARD_CHANGES, STOPPED, DRY, OUTPUT],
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
    long: "From the estate inventory's capacity (`aoex estm list capacity`): a host fits when its free vCPUs and memory hold the workload; the fitting hosts are ranked by the memory left after it, then the vCPUs; a draining or retired host, a host whose inventory is stale and a host that does not fit are listed with the reason. `--name` and `--label` say what the workload will be called: the placement rules about it are then kept too. Comes with the closed source add-on vift.enterprise; without it the command answers E501 not_in_edition.",
    phase: 0,
    flags: &[CPUS, MEMORY, PLACE_KIND, NEW_NAME, NEW_LABEL, OUTPUT],
    subs: &[],
}];

const SEARCH_SUBS: &[Cmd] = &[Cmd { name: "estates", about: "Find VMs and containers in several estates at once, each row with its estate", long: ENTERPRISE_LONG, phase: 0, flags: &[ESTATE_TEXT, ESTATES, OUTPUT], subs: &[] }];

const REPORT_SUBS: &[Cmd] = &[Cmd { name: "estates", about: "Per estate and host: the VMs, the containers, the capacity given and free, the hosts draining or retired", long: ENTERPRISE_LONG, phase: 0, flags: &[ESTATES, OUTPUT], subs: &[] }];

const DEFINE_SUBS: &[Cmd] = &[Cmd { name: "estate", about: "Name another estate and how its aoex is reached, for search and report across estates", long: ENTERPRISE_LONG, phase: 0, flags: &[ESTATE_NAME, VIA, DRY, OUTPUT], subs: &[] }];

/// What a placement rule is (the long help of its commands).
/// What `check placement` is (its long help).
const CHECK_PLACEMENT_LONG: &str = "Without --workload: every placement rule is held against where everything runs now (the inventory's workloads); a must rule that does not hold is exit 1, `aoex vift balance hosts` mends it. With --workload <name> --host host:<name> (and --kind, --label): a workload that is not there yet is held to the rules on the host it would run on — a must rule that forbids it is exit 1 with its words, a should rule is said and does not forbid, a rule that is not about it is not asked. `aoex vift create vm` and `aoex vift create container` ask this before they hand the call to the member: a new VM or container a must rule forbids on its platform's host is refused and nothing is made; `aoex vift advise placement` ranks the hosts where it may run. Enterprise edition (vift.enterprise).";
const RULE_LONG: &str = "A placement rule says which workloads stay on different hosts (apart), which stay on one host (together), which run only on some hosts (on) and which never run on some (off). A must rule is never broken by AO: `drain host`, `balance hosts` and `advise placement` keep it, and vvft and vcft refuse to make or move a workload against it, by hand or after a failover. A should rule is kept where another host does. A rule moves nothing by itself: `check placement` names what breaks it now, `balance hosts` mends it. Comes with the closed source add-on vift.enterprise; without it the command answers E501 not_in_edition.";

const BALANCE_SUBS: &[Cmd] = &[Cmd {
    name: "hosts",
    about: "Move workloads until the placement rules hold and no host is much more loaded than another",
    long: "A host's load is the fuller of its vCPUs and its memory, from the estate inventory's capacity. First the moves that mend a broken placement rule; then, while the most and the least loaded host lie further apart than the threshold, the one move that evens them most. Each move is asked of its member first (its own dry run); one it refuses is listed with the reason and another is looked for. A workload moves once in a run, a run makes at most `--limit` moves, and one that fails ends it. VMs only, unless `--kind` says more: they move live, a container is stopped and started. AO's own, draining and retired hosts and hosts whose inventory is stale are left alone. With one host labelled env=prod it runs with an approval only; `--dry-run` shows the moves and needs none. Comes with the closed source add-on vift.enterprise; without it the command answers E501 not_in_edition.",
    phase: 0,
    flags: &[BALANCE_HOST, BALANCE_KIND, LIMIT, THRESHOLD, COPY_STORAGE, DRY, OUTPUT],
    subs: &[],
}];

const DELETE_SUBS: &[Cmd] = &[Cmd { name: "pool", about: "Delete a resource pool that holds no share and no other pool", long: POOL_LONG, phase: 0, flags: &[POOL_NAME, OUTPUT], subs: &[] }, Cmd { name: "placement-rule", about: "Delete a placement rule; nothing moves", long: RULE_LONG, phase: 0, flags: &[RULE_NAME, DRY, OUTPUT], subs: &[] }, Cmd { name: "estate", about: "Delete an estate: it is taken out of search and report across estates", long: ENTERPRISE_LONG, phase: 0, flags: &[ESTATE_NAME, DRY, OUTPUT], subs: &[] }];

const WOULD_WORKLOAD: Flag = Flag { long: "workload", value: "WORKLOAD", takes: Takes::One, help: "a workload that is not there yet, by the name it would get: would it hold the rules on --host; empty = every rule where everything runs now" };
const WOULD_KIND: Flag = Flag { long: "kind", value: "KIND", takes: Takes::One, help: "with --workload: vm, container or pod; empty = vm" };
const WOULD_HOST: Flag = Flag { long: "host", value: "HOST", takes: Takes::One, help: "with --workload: the host it would run on (host:<name>)" };
const WOULD_LABEL: Flag = Flag { long: "label", value: "LABEL", takes: Takes::Many, help: "with --workload: a label it would carry (k=v), for the rules that name workloads by label; repeatable" };
const CHECK_SUBS: &[Cmd] = &[Cmd { name: "pools", about: "Check the resource pools: one above a limit, a share reserved and never confirmed, a share whose workload the inventory does not list; exit 1 when one is found", long: POOL_LONG, phase: 0, flags: &[OUTPUT], subs: &[] }, Cmd { name: "placement", about: "Check that every placement rule holds where everything runs now — or would hold for a new workload on a host; exit 1 when a must rule does not", long: CHECK_PLACEMENT_LONG, phase: 0, flags: &[WOULD_WORKLOAD, WOULD_KIND, WOULD_HOST, WOULD_LABEL, OUTPUT], subs: &[] }, Cmd { name: "host", about: "Check that a host answers on each of its connections", long: "", phase: 0, flags: &[NAME, OUTPUT], subs: &[] }];

const MEMBERS: &[Member] = &[
    Member { code: "vvft", title: "FT VM virtualisation", discipline: "vm" },
    Member { code: "vcft", title: "FT Container virtualisation", discipline: "container" },
];

const COMMANDS: &[Cmd] = &[
    Cmd { name: "add", about: "Register a host under management — `add host`", long: "", phase: 0, flags: &[], subs: ADD_SUBS },
    Cmd { name: "onboard", about: "Take a host under management in one run — `onboard host`", long: "", phase: 0, flags: &[], subs: ONBOARD_SUBS },
    Cmd { name: "apply", about: "Bring workloads to a desired state — `apply workloads`", long: "", phase: 0, flags: &[], subs: APPLY_SUBS },
    Cmd { name: "list", about: "List the hosts under management, or the platforms and engines on them — `list hosts`, `list platforms`", long: "", phase: 0, flags: &[], subs: LIST_SUBS },
    Cmd { name: "create", about: "Create a VM or a container — `create vm`, `create container`: handed to vvft or vcft; or a placement rule — `create placement-rule`", long: "", phase: 0, flags: &[], subs: CREATE_SUBS },
    Cmd { name: "show", about: "Show one host, or one platform or engine — `show host`, `show platform`", long: "", phase: 0, flags: &[], subs: SHOW_SUBS },
    Cmd { name: "update", about: "Change a host — `update host`", long: "", phase: 0, flags: &[], subs: UPDATE_SUBS },
    Cmd { name: "remove", about: "Take a host out of management — `remove host`", long: "", phase: 0, flags: &[], subs: REMOVE_SUBS },
    Cmd {
        name: "inventory",
        about: "Every VM and container of the estate, in one list, filtered by host, label, kind, state and owner",
        long: "The VMs and containers of every platform and engine the estate inventory holds (aoex estm list workloads) in one listing: kind, name, state, host, platform, class and owner. `--host` keeps the workloads of one host, `--label` those that carry the label, `--kind` vm, container or a container engine's type (oci · system · sandbox · hpc · wasm), `--state` one state, `--owner` the customer's workloads (customer) or AO's own (ao). Whose a workload is, its owner field says: AO's own carry the label ao.owner=<family> or the owner ao (`aoex estm set owner --owner ao`); every other owner is a customer's, whatever the class; a row that names no owner is AO's by its class (infra, service). The column WHOSE and the JSON's owned_by say it of every row, owner_from what said it (label, owner, class); AO's own are listed, never hidden.",
        phase: 0,
        flags: &[HOST, LABEL, KIND, STATE, OWNER, OUTPUT],
        subs: &[],
    },
    Cmd { name: "capacity", about: "CPU, memory and storage per host: what it has, what its VMs are given, what is free — VMs and containers together", long: CAPACITY_LONG, phase: 0, flags: &[HOST, OUTPUT], subs: &[] },
    Cmd { name: "events", about: "The events of both members in one stream: what vvft and vcft did, refused and heard, in order of time", long: EVENTS_LONG, phase: 0, flags: &[HOST, EVENTS_SOURCE, FOLLOW, EVENTS_LIMIT, EVENTS_DURATION, CORRELATE, CORR_RULES, CORR_WINDOW, CORR_ID, CORR_NOTIFY, OUTPUT], subs: &[] },
    Cmd { name: "watch", about: "Follow the platforms' own events — `watch events`", long: "", phase: 0, flags: &[], subs: WATCH_SUBS },
    Cmd { name: "search", about: "Find VMs and containers by name, label, image, port, address or node, in one list", long: "The estate inventory's search (aoex estm list workloads): every word of --text must be in the row — its name, a label, its image, a port, a disk, its node, platform, class, owner or state, or an address it has inside. A running libvirt VM's addresses are collected with the node (its network's leases, else the host's ARP table; read only), a row a family wrote carries its own; the JSON row names them as addresses.", phase: 0, flags: &[TEXT, OUTPUT], subs: SEARCH_SUBS },
    Cmd { name: "drain", about: "Empty a host before its maintenance or its end — `drain host`", long: "", phase: 0, flags: &[], subs: DRAIN_SUBS },
    Cmd { name: "balance", about: "Even the load of the hosts and mend broken placement rules — `balance hosts`", long: "", phase: 0, flags: &[], subs: BALANCE_SUBS },
    Cmd { name: "undrain", about: "Take a drained host back — `undrain host`", long: "", phase: 0, flags: &[], subs: UNDRAIN_SUBS },
    Cmd { name: "retire", about: "Retire a drained host for good — `retire host`", long: "", phase: 0, flags: &[], subs: RETIRE_SUBS },
    Cmd { name: "advise", about: "Advice with its reasons — `advise placement`", long: "", phase: 0, flags: &[], subs: ADVISE_SUBS },
    Cmd { name: "report", about: "Reports over several estates — `report estates`", long: "", phase: 0, flags: &[], subs: REPORT_SUBS },
    Cmd { name: "define", about: "Name another estate — `define estate`", long: "", phase: 0, flags: &[], subs: DEFINE_SUBS },
    Cmd { name: "delete", about: "Delete an estate or a placement rule — `delete estate`, `delete placement-rule`", long: "", phase: 0, flags: &[], subs: DELETE_SUBS },
    Cmd { name: "reserve", about: "Take a share of a resource pool — `reserve share`", long: "", phase: 0, flags: &[], subs: RESERVE_SUBS },
    Cmd { name: "confirm", about: "Hold a reserved share — `confirm share`", long: "", phase: 0, flags: &[], subs: CONFIRM_SUBS },
    Cmd { name: "release", about: "Give a share back — `release share`", long: "", phase: 0, flags: &[], subs: RELEASE_SUBS },
    Cmd { name: "members", about: "The members of the suite, the open and the closed source part of each, and whether each is installed here", long: "", phase: 0, flags: &[OUTPUT], subs: &[] },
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
    enterprise: "host drain and retire across the members (drain | undrain | retire host), search and reporting over several estates (search | report estates, define | drop | list estates), placement advice with its reasons (advise placement), placement rules (create | delete placement-rule, list placement-rules, check placement), load balancing (balance hosts)",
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

    const HOST_WRITE: &[(&str, Takes)] = &[("name", Takes::Must), ("address", Takes::One), ("connection", Takes::Many), ("asset", Takes::One), ("label", Takes::Many), ("output", Takes::One)];

    #[test]
    fn add_host_takes_the_name_address_connections_and_labels() {
        built("add host", HOST_WRITE, &["--name", "kvm1", "--address", "kvm1.example", "--connection", "a", "--connection", "b", "--label", "env=prod", "--label", "site=fra1", "--asset", "code:dc:kvm1-u12"]);
    }

    // tests: watch events
    #[test]
    fn watch_events_takes_the_host_and_the_duration() {
        built("watch events", &[("host", Takes::One), ("duration", Takes::One), ("output", Takes::One)], &["--host", "host:kvm1", "--duration", "8h"]);
    }

    // tests: apply workloads
    #[test]
    fn apply_workloads_must_have_its_file() {
        assert_eq!(flags("apply workloads"), [("file", Takes::Must), ("dry-run", Takes::Switch), ("output", Takes::One)]);
    }

    // tests: onboard host
    #[test]
    fn onboard_host_takes_the_host_its_platforms_and_the_steps() {
        built(
            "onboard host",
            &[("name", Takes::Must), ("address", Takes::One), ("connection", Takes::Many), ("asset", Takes::One), ("label", Takes::Many), ("platform", Takes::Many), ("engine", Takes::Many), ("steps", Takes::One), ("dry-run", Takes::Switch), ("output", Takes::One)],
            &["--name", "kvm1", "--address", "root@kvm1.example", "--platform", "libvirt+ssh://kvm1/system", "--platform", "libvirt+ssh://kvm1/session", "--engine", "podman://kvm1", "--steps", "register,check", "--dry-run", "true"],
        );
    }

    // tests: check placement
    #[test]
    fn check_placement_takes_a_workload_that_is_not_there_yet() {
        built("check placement", &[("workload", Takes::One), ("kind", Takes::One), ("host", Takes::One), ("label", Takes::Many), ("output", Takes::One)], &["--workload", "web3", "--kind", "vm", "--host", "host:kvm2", "--label", "tier=web"]);
    }

    #[test]
    fn update_host_takes_what_add_host_takes() {
        built("update host", HOST_WRITE, &["--name", "kvm1", "--address", "kvm1b.example"]);
    }

    #[test]
    fn remove_host_takes_the_name_and_force() {
        built("remove host", &[("name", Takes::Must), ("force", Takes::Switch), ("output", Takes::One)], &["--name", "kvm1", "--force", "true"]);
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
        built("show platform", &[("platform", Takes::Must), ("output", Takes::One)], &["--platform", "libvirt+ssh://kvm1/system"]);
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
    fn events_follow_is_a_switch_and_the_stream_takes_a_limit_and_a_duration() {
        built("events", &[("host", Takes::One), ("source", Takes::One), ("follow", Takes::Switch), ("limit", Takes::One), ("duration", Takes::One), ("correlate", Takes::Switch), ("rules", Takes::One), ("window", Takes::One), ("id", Takes::One), ("notify", Takes::Switch), ("output", Takes::One)], &["--host", "host:kvm1", "--follow", "true", "--duration", "30s"]);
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
                "add host", "onboard host", "apply workloads", "list hosts", "list platforms", "list placement-rules", "list pools", "list estates", "create vm", "create placement-rule", "create pool", "create container", "show host", "show pool", "show platform", "update host", "update pool", "remove host", "inventory", "capacity", "events", "watch events", "search", "search estates", "drain host", "balance hosts", "undrain host", "retire host",
                "advise placement", "report estates", "define estate", "delete pool", "delete placement-rule", "delete estate", "reserve share", "confirm share", "release share", "members", "info", "docs", "config", "check", "check pools", "check placement", "check host"
            ]
        );
        // no command is left to build
        assert_eq!(leaves(&FAMILY).into_iter().filter(|(_, c)| c.phase > 0).map(|(p, _)| p).collect::<Vec<_>>(), Vec::<String>::new());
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
