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
- The competitor cells are to verify: the research with sources per product is not done; a cell is filled only with a source.
- The licence tier a cell depends on is named in the cell (a community or business edition).

## 2. Feature matrix

### 2.1 vift's own rows

| Row | Capability | vift | VMware vCenter / Aria | Nutanix Prism | Proxmox VE | Cockpit | Incus UI | Portainer | Rancher | OpenShift console | HPE Morpheus |
|---|---|---|---|---|---|---|---|---|---|---|---|
| V1 | One pane over several VM platforms and container engines | **partial** — `list platforms`, `show platform`, `inventory`: one list of both members from the estate inventory; no shared platform client in the suite | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| V2 | VMs and containers in one inventory, with kind, host, state, owner | **full** — `aoex estm list workloads` | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| V3 | Hosts under management as objects (connections, labels, which platforms run there) | **partial** — `add | update | remove | list | show | check host`: the register, its labels, the platforms on a host; the host bound to its asum asset (`--asset` by id, code or serial, kept by its id; one asset, one host; `show host` reads its name, class and gaps from asum) | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| V4 | Capacity per host, VMs and containers together | **full** — `capacity`: the estate's nodes as their collection measured them, and the hosts reached only over a platform's API (Proxmox VE, vSphere, Nutanix) as the platform says them, marked not measured; `--host` finds either | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| V5 | Merged live event stream across platforms and engines | **partial** — `events`: the event records of both members (what each did, refused, and heard of a libvirt platform vvft follows) in one order of time, each with its member, by host; `--follow` asks both again every two seconds; a platform's or an engine's own events are in it only where a member follows them (vvft A2, vcft C18) | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| V6 | Search across VMs and containers by name, label, image, address | **full** — `search`: name, label, image, port, node and the addresses a VM has inside (a running libvirt VM's, from its network's leases or the host's ARP table; a family's row carries its own) | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| V7 | Host onboarding as one workflow (register, check, discover, ingest, probe, monitor) | **missing** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| V8 | Host drain and retire with an approval gate | **full** — `drain host`, `undrain host`, `retire host` (vift.enterprise): the VMs move through vvft, the containers and pods through vcft, what stays is named with the reason, the host takes nothing new; a host labelled env=prod with an approval only | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| V9 | AO's own workloads marked, not hidden (owner column) | **full** — `inventory`: every row says whose it is (`owned_by`, the columns OWNER and WHOSE) by its owner field — the label `ao.owner=<family>` or the owner `ao` set by `aoex estm set owner` — and by its class only where it names none; `--owner ao | customer` follows it | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| V10 | Rights per operation and scope, the same on CLI, REST and GUI | **missing** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| V11 | Desired-state apply with a dry-run diff | **missing** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| V12 | Placement advice with its reasons | **full** — `advise placement` (vift.enterprise): every host ranked from the inventory's capacity and the placement rules, each with its reasons | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| V13 | Search and report over several estates | **full** — `search estates`, `report estates` (vift.enterprise): each row with its estate, an estate that does not answer named | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| V14 | Placement rules: workloads apart or together, on or off hosts, must or should | **partial** — `create placement-rule`, `delete placement-rule`, `list placement-rules`, `check placement` (vift.enterprise): kept by the drain, the balance and the advice; a failover and a create by hand do not ask them | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| V15 | Load balancing across hosts | **full** — `balance hosts` (vift.enterprise): broken rules first, then the moves that even vCPU and memory load, each checked before it is made; by hand or on a schedule | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |

### 2.2 The standard row groups

- The groups and their ids: [`ao/docs/md/gap-analysis-standard-rows.md`](../../../ao/docs/md/gap-analysis-standard-rows.md).
- Notification destinations (N1–N26): vift raises no events of its own yet, so its only notice is a run's — partial where the notifier ntfr has the destination, missing where ntfr lacks it.
- User exits (UX1–UX9): the shared parser's exit points; every command is built; the exit points wrap each of them.
- Run constraints (RC1–RC6): every command runs under wlen like every family's; graded as the fleet's shared layer.
- Event correlation (EC1–EC6): missing — `events` merges the members' event records, it does not correlate them.
- Learning and fulfilment (LF): values, not grades; to fill when the activities are built.

| Row | Capability | vift | VMware vCenter / Aria | Nutanix Prism | Proxmox VE | Cockpit | Incus UI | Portainer | Rancher | OpenShift console | HPE Morpheus |
|---|---|---|---|---|---|---|---|---|---|---|---|
| N1 | Email (SMTP) notifications | **partial** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N2 | Generic outbound webhook (JSON POST) | **partial** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N3 | Slack | **partial** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N4 | Microsoft Teams | **partial** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N5 | Mattermost | **partial** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N6 | Google Chat | **missing** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N7 | Matrix | **partial** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N8 | Rocket.Chat | **missing** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N9 | Discord | **missing** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N10 | Telegram | **missing** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N11 | PagerDuty | **partial** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N12 | Opsgenie / Jira Service Management alerts | **partial** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N13 | Splunk On-Call (VictorOps) | **missing** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N14 | SMS | **partial** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N15 | Mobile push (ntfy, Gotify, own app) | **partial** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N16 | Prometheus Alertmanager | **partial** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N17 | Syslog / CEF | **partial** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N18 | Splunk HEC (HTTP Event Collector) | **missing** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N19 | SNMP trap | **missing** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N20 | ServiceNow incident | **missing** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N21 | Jira issue | **missing** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N22 | Own incident record (AO: an icsf incident; elsewhere: the product's own incident or ITSM module) | **partial** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N23 | Routing per family or area, event, severity and job | **partial** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N24 | Escalation and on-call (time-based levels, on-call rotas) | **partial** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N25 | Acknowledge / resolve back (two-way with the target) | **partial** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| N26 | Throttling / de-duplication of notifications | **partial** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| UX1 | Named, documented exit points at moments of the product's operations (before, after, on failure) | **partial** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| UX2 | A no-code exit: an existing operation, job or workflow of the product attached to an exit point, with its parameters | **partial** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| UX3 | Conditions on when an exit fires (policy or job, outcome, time window, fields) | **partial** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| UX4 | A `before` exit can veto the operation, with a message the operator sees | **partial** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| UX5 | The exit is governed like the work itself: rights to attach it, approval by a second person, an audit record, its own run record, retries, timeout | **partial** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| UX6 | Script exit (shell, PowerShell, Python) with a timeout | **missing** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| UX7 | Script exit isolated: sandbox, resource limits, network and file-system restrictions | **missing** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| UX8 | Exits configured as data in layers (estate-wide and per product), through GUI, CLI and API | **partial** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| UX9 | Code-level extension: SDK, plug-ins, providers, custom node or job types | **partial** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| RC1 | Per-step time limit | **partial** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| RC2 | Per-step resource limits (CPU, memory, GPU, placement) | **partial** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| RC3 | One declaration for time and resources | **partial** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| RC4 | One enforcer for workflow steps and commands run on their own | **full** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| RC5 | The limits visible with the work | **full** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| RC6 | The end reason per step | **full** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| EC1 | Deduplication: repeated events of the same source/key become one event, with a count / first / last seen | **missing** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| EC2 | Rule-based grouping across sources and assets (match, key, time window) | **missing** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| EC3 | Topology-aware root / symptom: a dependent's events grouped under the root cause | **missing** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| EC4 | Standing correlation over the live stream (not only a one-shot command) | **missing** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| EC5 | One notification / ticket per correlated event, not per member | **missing** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| EC6 | Correlated events visible with their members: CLI and GUI view, drill-down to members | **missing** | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| | **Learning and fulfilment** (values, not grades) | |  |  |  |  |  |  |  |  |  |
| LF1 | Concepts before a first run | **2** (the activity, its parameters) | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| LF2.1 | GUI: list every VM and container of one host | not measured | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| LF3.1 | CLI: list every VM and container of one host | `aoex vift inventory --host host:<name>` | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| LF4 | Time to learn: official training to operator (administrator) level | no course yet (acds) | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| LF5 | Errors prevented before the run (E1–E8), checked after it (V) | not measured | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| LF6 | Same activity on every surface (CLI · GUI · workflow step · REST) | **4 of 4** for the built commands — one table, one card | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |
| LF7.1 | Side steps for the first run | not measured | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify | to verify |

## 3. Gaps — where vift is behind

- vift's own rows: 15 — 8 full (V2, V4, V6, V8, V9, V12, V13, V15), 4 partial (V1, V3, V5, V14), 3 missing (V7, V10, V11).
- Behind: the stream of events is the members' records asked again, not the platforms' own streams (V5); rights per operation and scope are the fleet's access gate alone (V10); host onboarding as one workflow (V7) and desired-state apply (V11) are not built.

## 4. Outstanding features (target)

- One activity model on every surface: a VM or container operation is the same command on the CLI, a REST call, a GUI action and a workflow step, gated by the same permission.
- One client per platform shared by the families that need it (protection, snapshots, discovery, extraction), with AO's own workloads marked, not hidden.
- Policies as parameter sets: sizes and image trust are policies of the commands, not separate objects.
