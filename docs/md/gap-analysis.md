---
kind: analysis
---

# VIFT gap analysis

## AO fault-tolerant virtualisation against 9 products

*Consumers: product management and sales engineering for vift, the authors of vift's why-we-win.md*

## 1. Scope and method

### 1.1 The scope rule

- A competitor is compared only where its scope matches; a row outside a product's scope is n/a, with the reason.
- The suite's rows are the ones that span both members: VMs and containers in one view, the hosts under management, capacity per host, merged events, cross-member search, host onboarding and drain.
- A competitor that manages only VMs (vCenter, Prism) or only containers (Portainer) is compared on the half it covers; the other half is n/a.
- Rancher and OpenShift are compared on node-level and VM rows only: Kubernetes cluster management is out of AO's scope.
- The member rows (VM lifecycle, container lifecycle, images) are in [`vvft/docs/md/gap-analysis.md`](../../../vvft/docs/md/gap-analysis.md) and [`vcft/docs/md/gap-analysis.md`](../../../vcft/docs/md/gap-analysis.md).

### 1.2 How the cells are filled

- Grades: full, full†, partial, missing, to verify.
- The vift column says what is built; a row not built is graded missing.
- A competitor cell is filled only with a source: the cells of the rows V1, V2, V4–V8, V10, V11, V13–V15 carry the grade of the suite's gap analysis with its row (§5); every other competitor cell is to verify.
- The licence tier a cell depends on is named in the cell (a community or business edition).

## 2. Feature matrix

### 2.1 vift's own rows

| Row | Capability | vift | VMware vCenter / Aria | Nutanix Prism | Proxmox VE | Cockpit | Incus UI | Portainer | Rancher | OpenShift console | HPE Morpheus |
|---|---|---|---|---|---|---|---|---|---|---|---|
| V1 | One pane over several VM platforms and container engines | **partial** — `list platforms`, `show platform`, `inventory`: one list of both members from the estate inventory; no shared platform client in the suite | missing (R1) | to verify | missing (R1) | to verify | to verify | partial (R1) | partial‡ (R1) | missing‡ (R1) | partial (R1) |
| V2 | VMs and containers in one inventory, with kind, host, state, owner | **full** — `aoex estm list workloads` | partial (R20) | to verify | full‡ (R20) | to verify | to verify | missing‡ (R20) | partial‡ (R20) | full‡ (R20) | partial (R20) |
| V3 | Hosts under management as objects (connections, labels, which platforms run there) | **partial** — `add | update | remove | list | show | check host`: the register, its labels, the platforms on a host; the host bound to its asum asset (`--asset` by id, code or serial, kept by its id; one asset, one host; `show host` reads its name, class and gaps from asum) | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| V4 | Capacity per host, VMs and containers together | **full** — `capacity`: the estate's nodes as their collection measured them, and the hosts reached only over a platform's API (Proxmox VE, vSphere, Nutanix) as the platform says them, marked not measured; `--host` finds either | full (R10) | full‡ (R10) | full‡ (R10) | to verify | to verify | to verify | full‡ (R10) | full‡ (R10) | to verify |
| V5 | Merged live event stream across platforms and engines | **full†** — `events`: the event records of both members (what each did, refused, and heard of a platform it follows) in one order of time, each with its member, by host; `--follow` asks both again every two seconds; `watch events` starts the members' watcher for every platform and engine at once and names what is not followed, the stream marks what a platform said (`--source platform`); a platform's or an engine's own events are in it only where a member follows them — libvirt, the VM platforms reached over their APIs (their lists, and the logs of Proxmox VE and vSphere) , Podman's stream and every other engine's lists, Kubernetes among them; live on libvirt and Podman, the others against stand-ins (vvft A2, vcft C18) | to verify | to verify | full‡ (R21) | to verify | to verify | n/a — containers only (R21) | to verify | full‡ (R21) | to verify |
| V6 | Search across VMs and containers by name, label, image, address | **full** — `search`: name, label, image, port, node and the addresses a VM has inside (a running libvirt VM's, from its network's leases or the host's ARP table; a family's row carries its own) | to verify | to verify | full‡ (R21) | to verify | to verify | n/a — containers only (R21) | to verify | full‡ (R21) | to verify |
| V7 | Host onboarding as one workflow (register, check, discover, ingest, probe, monitor) | **full†** — `onboard host`: the six steps in one run, each a command of its own (vift, disc, vvft, vcft), stopped at the step that fails, repeatable, with a dry run; proven against a stand-in of the other families, not yet on a host | full (R13) | full (R13) | full (R13) | to verify | to verify | n/a — containers only (R13) | full (R13) | full‡ (R13) | full (R13) |
| V8 | Host drain and retire with an approval gate | **full** — `drain host`, `undrain host`, `retire host` (vift.enterprise): the VMs move through vvft, the containers and pods through vcft, what stays is named with the reason, the host takes nothing new; a host labelled env=prod with an approval only | partial — drain and maintenance full (R13); no approval by a second person in the product itself (R23) | partial — drain and maintenance full (R13); no approval by a second person in the product itself (R23) | partial — drain and maintenance full (R13); no approval by a second person in the product itself (R23) | to verify | to verify | n/a — containers only (R13) | partial — drain and maintenance full (R13); no approval by a second person in the product itself (R23) | partial — drain and maintenance full‡ (R13); no approval by a second person in the product itself (R23) | partial — drain and maintenance full (R13); no approval by a second person in the product itself (R23) |
| V9 | AO's own workloads marked, not hidden (owner column) | **full** — `inventory`: every row says whose it is (`owned_by`, the columns OWNER and WHOSE) by its owner field — the label `ao.owner=<family>` or the owner `ao` set by `aoex estm set owner` — and by its class only where it names none; `--owner ao | customer` follows it | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| V10 | Rights per operation and scope, the same on CLI, REST and GUI | **partial** — one permission per operation of the suite's own commands (read, operate, change, configure; four eyes for the add-on's commands on a production host), checked before the command runs on every surface; the members' commands declare their rights in the specification too, so the router and the GUI know them before a call; a grant narrowed to a host, a platform or a label is the access check's and is not proven for the suite's commands | partial (R23) | partial (R23) | partial (R23) | to verify | to verify | partial (R23) | to verify | to verify | partial (R23) |
| V11 | Desired-state apply with a dry-run diff | **full†** — `apply workloads --file`: VMs and containers made, changed, started, stopped, deleted where they differ from the file, every call asked as a dry run first, repeatable; the CPUs, memory, labels, image and state are compared and changed; the disks and network cards of a VM, the mounts, ports and networks of a container are compared and a difference is said, never changed; proven against a stand-in of the members | full (R25) | full‡ (R25) | partial‡ (R25) | to verify | to verify | full (R25) | full‡ (R25) | full‡ (R25) | to verify |
| V12 | Placement advice with its reasons | **full** — `advise placement` (vift.enterprise): every host ranked from the inventory's capacity and the placement rules, each with its reasons | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| V13 | Search and report over several estates | **full** — `search estates`, `report estates` (vift.enterprise): each row with its estate, an estate that does not answer named | full‡ (R22) | full (R22) | to verify | to verify | to verify | full (R22) | full (R22) | to verify | to verify |
| V14 | Placement rules: workloads apart or together, on or off hosts, must or should | **full** — `create placement-rule`, `delete placement-rule`, `list placement-rules`, `check placement` (vift.enterprise): kept by the drain, the balance and the advice, and asked by `create vm` and `create container` before the member makes anything (`check placement --workload … --host …`); vvft and vcft hold them themselves when they make a workload, move it by hand, empty a host or restart it after a failover; one record for every node (the estate store) | full (R11) | full (R11) | full (R11) | to verify | to verify | to verify | full (R11) | full‡ (R11) | full (R11) |
| V15 | Load balancing across hosts | **full** — `balance hosts` (vift.enterprise): broken rules first, then the moves that even vCPU and memory load, each checked before it is made; by hand or on a schedule | full (R12) | full (R12) | full (R12) | to verify | to verify | n/a — containers only (R12) | to verify | full (R12) | to verify |

### 2.2 The standard row groups

- The groups and their ids: [`ao/docs/md/gap-analysis-standard-rows.md`](../../../ao/docs/md/gap-analysis-standard-rows.md).
- Notification destinations (N1–N26): vift's notices are a run's and a correlated event's (`vift.events.correlated`); its members' go the same way — the grade is the notifier ntfr's for the destination.
- User exits (UX1–UX9): the shared parser's exit points; every command is built; the exit points wrap each of them.
- Run constraints (RC1–RC6): every command runs under wlen like every family's; graded as the fleet's shared layer.
- Event correlation (EC1–EC6): EC1–EC5 full, EC6 partial — `events --correlate true` folds the members' events with the fleet's correlator (rules, topology, a standing form, one notice per correlated event); a GUI view of the correlated events is not built.
- Learning and fulfilment (LF): values, not grades; LF4, LF5 and LF7.1 with their evidence in §2.3.

| Row | Capability | vift | VMware vCenter / Aria | Nutanix Prism | Proxmox VE | Cockpit | Incus UI | Portainer | Rancher | OpenShift console | HPE Morpheus |
|---|---|---|---|---|---|---|---|---|---|---|---|
| N1 | Email (SMTP) notifications | **full** — ntfr's typed channel; vift's notices go through ntfr | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N2 | Generic outbound webhook (JSON POST) | **full** — ntfr's typed channel; vift's notices go through ntfr | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N3 | Slack | **full** — ntfr's typed channel; vift's notices go through ntfr | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N4 | Microsoft Teams | **full** — ntfr's typed channel; vift's notices go through ntfr | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N5 | Mattermost | **full** — ntfr's typed channel; vift's notices go through ntfr | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N6 | Google Chat | **full** — ntfr's typed channel; vift's notices go through ntfr (not proven against the real service) | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N7 | Matrix | **full** — ntfr's typed channel; vift's notices go through ntfr | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N8 | Rocket.Chat | **full** — ntfr's typed channel; vift's notices go through ntfr (not proven against the real service) | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N9 | Discord | **full** — ntfr's typed channel; vift's notices go through ntfr (not proven against the real service) | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N10 | Telegram | **full** — ntfr's typed channel; vift's notices go through ntfr (not proven against the real service) | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N11 | PagerDuty | **full** — ntfr's typed channel; vift's notices go through ntfr | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N12 | Opsgenie / Jira Service Management alerts | **full** — ntfr's typed channel; vift's notices go through ntfr | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N13 | Splunk On-Call (VictorOps) | **full** — ntfr's typed channel; vift's notices go through ntfr (not proven against the real service) | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N14 | SMS | **full** — ntfr's typed channel; vift's notices go through ntfr | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N15 | Mobile push (ntfy, Gotify, own app) | **full** — ntfr's typed channel; vift's notices go through ntfr | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N16 | Prometheus Alertmanager | **full** — ntfr's typed channel; vift's notices go through ntfr | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N17 | Syslog / CEF | **full** — ntfr's typed channel; vift's notices go through ntfr | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N18 | Splunk HEC (HTTP Event Collector) | **full** — ntfr's typed channel; vift's notices go through ntfr (not proven against the real service) | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N19 | SNMP trap | **full** — ntfr's typed channel (proven against net-snmp) | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N20 | ServiceNow incident | **partial** — ntfr's desk destination in the closed source part; no recorded run against a real instance | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N21 | Jira issue | **partial** — ntfr's desk destination in the closed source part; no recorded run against a real instance | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N22 | Own incident record (AO: an icsf incident; elsewhere: the product's own incident or ITSM module) | **full** — ntfr's desk destination `icsf`; vift's notices take the same route | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N23 | Routing per family or area, event, severity and job | **full** — ntfr routes per family, event and severity; vift's notices carry the family and the event name | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N24 | Escalation and on-call (time-based levels, on-call rotas) | **full** — ntfr's rotas with stand-ins and its multi-level escalation until acknowledged; vift's notices are routed like every family's | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N25 | Acknowledge / resolve back (two-way with the target) | **partial** — ntfr reads the acknowledgement back (PagerDuty, Opsgenie, Splunk On-Call, Alertmanager); no recorded run against the real services | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N26 | Throttling / de-duplication of notifications | **full** — ntfr's suppression per route; vcft sets a dedup key per object and kind | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| UX1 | Named, documented exit points at moments of the product's operations (before, after, on failure) | **full** — every command has its points `vift.<activity>.before`, `.after`, `.failed` (`aoex vift exits points`); the ones vift names stand in `specs/exits/exits.yaml` with their fields | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| UX2 | A no-code exit: an existing operation, job or workflow of the product attached to an exit point, with its parameters | **partial** — an AO command, a stored policy or a card attached with its parameters (`exits attach`); around a run an engine starts only the veto points are asked | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| UX3 | Conditions on when an exit fires (policy or job, outcome, time window, fields) | **partial** — policy, command, outcome, fields, time window and calendar (`when:`); not around a run an engine starts | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| UX4 | A `before` exit can veto the operation, with a message the operator sees | **full** — the points `veto: true` before what makes, changes, moves or deletes; a non-zero exit blocks the command with its message, exit code 4, an engine's step as well | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| UX5 | The exit is governed like the work itself: rights to attach it, approval by a second person, an audit record, its own run record, retries, timeout | **partial** — the right configure, a second person's approval, an audit record, its own run record, retries, timeout; it runs as the caller, not as the attachment's owner | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| UX6 | Script exit (shell, PowerShell, Python) with a timeout | **full** — shell and Python with a timeout, approved by a second person | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| UX7 | Script exit isolated: sandbox, resource limits, network and file-system restrictions | **full** — a transient unit: no network, a read-only file system but its scratch, limits of CPU, memory, tasks and output | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| UX8 | Exits configured as data in layers (estate-wide and per product), through GUI, CLI and API | **partial** — data in layers (estate, product, family) by CLI and file; no GUI page | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| UX9 | Code-level extension: SDK, plug-ins, providers, custom node or job types | **partial** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| RC1 | Per-step time limit | **full** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| RC2 | Per-step resource limits (CPU, memory, GPU, placement) | **partial** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| RC3 | One declaration for time and resources | **full** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| RC4 | One enforcer for workflow steps and commands run on their own | **full** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| RC5 | The limits visible with the work | **full** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| RC6 | The end reason per step | **full** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| EC1 | Deduplication: repeated events of the same source/key become one event, with a count / first / last seen | **full** — `events --correlate true`: the same event repeated within its rule's window is one, with count, first and last seen | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| EC2 | Rule-based grouping across sources and assets (match, key, time window) | **full** — rules of the fleet's correlator (match, key, window) over both members' events and every asset; shipped rules, the setting `vift.events.correlation`, `--rules`, `--window` | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| EC3 | Topology-aware root / symptom: a dependent's events grouped under the root cause | **full** — a workload's events stand under its platform's, a platform's under its host's (root and symptoms), from the host register and the URIs | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| EC4 | Standing correlation over the live stream (not only a one-shot command) | **full** — `events --correlate true --follow true`: opened, updated, closed over the stream | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| EC5 | One notification / ticket per correlated event, not per member | **full** — `--notify true`: one notice `vift.events.correlated` per correlated event through ntfr, one dedup key, triggered, updated, resolved | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| EC6 | Correlated events visible with their members: CLI and GUI view, drill-down to members | **partial** — CLI: the correlated events with their members (`--id`, `--output json`); a GUI view is not built | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| | **Learning and fulfilment** (values, not grades) | |  |  |  |  |  |  |  |  |  |
| LF1 | Concepts before a first run | **2** (the activity, its parameters) | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| LF2.1 | GUI: list every VM and container of one host | not measured | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| LF3.1 | CLI: list every VM and container of one host | `aoex vift inventory --host host:<name>` | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| LF4 | Time to learn: official training to operator (administrator) level | operator: no virtualisation course of that level — the platform's operator courses AO101 1 h 43 min + AO121 1 h 52 min + AO122 1 h 13 min = 4 h 48 min (GUI and command line; AO Academy); administrator: no course of its own | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| LF5 | Errors prevented before the run (E1–E8), checked after it (V) | **7 of 8** (E1–E5, E7, E8) and V — §2.3; E6 does not apply: no vift command takes a secret | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| LF6 | Same activity on every surface (CLI · GUI · workflow step · REST) | **4 of 4** for the built commands — one table, one card | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| LF7.1 | Side steps for the first run | a 2 · b 1 · c 0, risky 0 — §2.3 | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |

### 2.3 The learning values

- The method and the eight error classes: [`ao/docs/md/learning-and-fulfilment.md`](../../../ao/docs/md/learning-and-fulfilment.md).
- The activity measured (LF2.1, LF3.1, LF5, LF7.1): list every VM and container of one host.

**LF4 — time to learn.**

- AO Academy has no course on virtual machines and containers at operator or administrator level.
- What an operator of vift takes today is the platform's: AO101 (1 h 43 min), AO121 Operating AO from the GUI (1 h 52 min), AO122 The aoex command line for operators (1 h 13 min) — 4 h 48 min.
- The course catalogue: [`acds/docs/md/curriculum.md`](../../../acds/docs/md/curriculum.md).

**LF5 — errors prevented before the run, checked after it.**

| Class | What vift refuses or offers | Where |
|---|---|---|
| E1 a missing must | a command without its must (`show host` without `--name`, `search` without `--text`, `advise placement` without `--memory`) never starts | the command table's `Takes::Must` (`lib/core/src/surface.rs`), the shared parser's 8002E |
| E2 an unknown parameter | a flag the command does not have is refused, exit 2 | `lib/core/src/surface.rs` test helper `built` (`--no-such-flag` refused for every built command) |
| E3 a wrong value | `--output` outside text and json, `--owner` outside customer and ao, a host name with other characters, `--limit 0`, `--duration soon`, a label that is no k=v, an asset reference that is no id, code or serial | `cli/src/hosts.rs` (`host_name`, `labels`, `asset_ref`, `passes`), `cli/src/events.rs` (`limit_of`, `duration_of`) |
| E4 a wrong endpoint or pair | a container engine as the platform of `create vm`, a VM platform in `create container`: refused by name before the member is called | `cli/src/main.rs` (`handover`) |
| E5 a target that cannot take the change | a host registered twice, an asset bound to another host, `remove host` while the inventory lists workloads on it or does not answer, `retire host` while a workload is left | `cli/src/hosts.rs` (`add`, `bind`, `remove`); `hosts-and-estates.md` |
| E6 a secret given as a value | does not apply: no command of vift takes a secret; a host's connections are names of platforms registered with the members | `lib/core/src/surface.rs` (`CONNECTION`) |
| E7 a check without running | `--dry-run true` on every change (`add`, `update`, `remove host`, `create vm`, `create container`, drain, undrain, retire, balance, the placement rules, the estates): the calls to the members and the state now, nothing changed; `advise placement` and `check placement` change nothing | the dry-run registry's records of vift; `cli/tests/dry_run_latch.rs` |
| E8 four eyes | drain, retire and balance of a host labelled env=prod run with a second person's approval only (vift.enterprise) | `cli/src/main.rs` (`needs_approval`) |
| V after the run | `check host` (the address and every connection answer), `check placement` (every rule holds where everything runs now), the drain's list of what stayed with each reason | `cli/src/hosts.rs` (`check`); `hosts-and-estates.md` |

**LF7.1 — side steps for the first run.**

| # | Side step | Class |
|---|---|---|
| 1 | `aoex vift install` — one command | b |
| 2 | the members vvft and vcft and the inventory estm come with it (`repo.conf` `DEP_FAMILIES`) | a |
| 3 | the node's collection: estm's schedule `estm-collect` reads every node every 5 minutes; a node not collected yet is read at the call | a |

- No host has to be registered for the activity: `--host` takes a node of the estate by its name.
- No file is written by hand and no other tool is needed: 0 of class c, 0 risky.
- A platform beyond the own nodes adds one command of class b (`aoex vift vvft add platform`).

## 3. Gaps — where vift is behind

- vift's own rows: 15 — 9 full (V2, V4, V6, V8, V9, V12–V15), 3 full† (V5, V7, V11), 3 partial (V1, V3, V10), none missing.
- Behind: a grant narrowed to a host, a platform or a label is not proven for the suite's commands (V10); host onboarding as one workflow is proven against a stand-in only (V7); desired-state apply changes CPUs, memory, labels, image and state; a difference of disks, cards, mounts, ports or networks it says and leaves to a person (V11).

## 4. Outstanding features (target)

- One activity model on every surface: a VM or container operation is the same command on the CLI, a REST call, a GUI action and a workflow step, gated by the same permission.
- One client per platform shared by the families that need it (protection, snapshots, discovery, extraction), with AO's own workloads marked, not hidden.
- Policies as parameter sets: sizes and image trust are policies of the commands, not separate objects.

## 5. Sources of the competitor cells

- A cell with a row in brackets (R1 … R30) is the grade of that row in the suite's gap analysis of vift, which compares the suite as a whole against these products; the row there names what was compared.
- **‡**: the grade rests on the product's scope as its vendor documents it in general; it was not checked again.
- **n/a**: outside the product's scope.
- A cell that still says to verify has no source yet; no product was installed or tried for these cells.
- Columns: VMware vCenter / Aria = VMware vSphere 9 / vCenter in VMware Cloud Foundation 9; Nutanix Prism = Nutanix AHV with Prism Central; Proxmox VE = 9.1 / 9.2; Portainer = Business Edition; Rancher = SUSE Virtualization (Harvester) 1.6 / 1.7 with Rancher; OpenShift console = Red Hat OpenShift Virtualization 4.20; HPE Morpheus = HPE Morpheus VM Essentials.
- Cockpit and Incus UI are not columns of the suite's analysis: their cells stay to verify.
- VMware Cloud Foundation 9.0: https://blogs.vmware.com/cloud-foundation/2025/06/23/vsphere-in-vcf-9-0-whats-new/
- Proxmox VE 9.1: https://proxmox.com/en/about/company-details/press-releases/proxmox-virtual-environment-9-1
- Nutanix: https://www.nutanix.com/blog/what-is-new-in-the-latest-ahv-release ; https://www.nutanix.com/blog/next-gen-nutanix-cloud-manager
- Red Hat OpenShift Virtualization 4.20: https://docs.redhat.com/en/documentation/openshift_container_platform/4.20/html/virtualization/release-notes
- HPE Morpheus VM Essentials: https://www.hpe.com/int/en/products/software/morpheus-software/virtualization.html
- SUSE Virtualization: https://documentation.suse.com/cloudnative/virtualization/v1.7/en/release-notes/v1.7.1.html
- Portainer: https://github.com/portainer/portainer ; https://hub.docker.com/r/portainer/portainer-ee
