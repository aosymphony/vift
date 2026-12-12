---
kind: architecture
---

# ao-vift architecture

## AO fault-tolerant virtualisation — the place in the suite, the crates, the objects, the boundaries

*Consumers: engineers, architects, technical reviewers*

## The place in the suite

- The suite vift holds what its members share: the hosts under management, the model and the endpoint URIs, the clients of platforms that serve both members (Incus, Proxmox VE, OCI distribution), the combined estate view, the cross-member commands.
- vvft holds the VM platform clients, VM templates, VM disk images, VM snapshots and standalone microVMs.
- vcft holds the OCI, system container, HPC and Wasm engine clients, the runtime classes, images, registries, signing, scanning and stacks.
- The members build with the suite's library crates (the `lib` plane); the suite installs its members (`DEP_FAMILIES`).
- A platform that serves both members (Incus, Proxmox VE) has its client in the suite, so that no member depends on a sibling.

## The crates

| Crate | Path | What |
|---|---|---|
| `vift-lib-core` | `lib/core` | the command table (`surface.rs`: every command, its help, flags and phase) and the verbs every VIFT family shares — `info`, `docs`, `config`, `check` and the catalogued answer of a command not built yet |
| `aoex-vift` | `cli` | the command: its clap tree is built from the table; the shared parser of ao-clap (policies, empty values, the access gate); `serve` through ao-clap `command_spec::rest` |

- The table is the one definition: the man pages (`cli/man`), the CLI spec (`specs/run/cli/cli.yaml`) and the atomic cards (`specs/run/wf/atomic`) are generated from it.

## The objects

| Object | Identity | What it carries |
|---|---|---|
| host | `host:<name>` | a machine under management — bare metal or itself a VM — with its connections and labels; the asset itself is in uasm, vift holds its management binding |
| platform or engine | `<scheme>://<host-or-endpoint>[/<scope>]` | a provider instance of a member: a hypervisor or VM platform (vvft), an OCI or system container engine (vcft) |
| workload (read-only union) | the member's URI | every VM and container of every registered platform, with its kind: vm · oci · system · sandbox · hpc · wasm |

- An object command takes `--target <uri>`; the URI's scheme is the platform's or engine's kind, so no command has a `--kind`.
- `--source` appears only where a command has a direction (a template from a VM, an image copy).

## One provider, several users

- The client of a provider lives in exactly one place: the member whose purpose is to drive it, or the suite when both members drive it.
- Other families contribute their own parts (prot restore targets and drill sandboxes, snap snapshots, disc discoverers, extr extraction, wlen task runtimes) and build with that client crate.
- Workloads that belong to AO itself are marked (`ao.owner=<family>`, `ao.run=<id>`), listed read-only with their owner, and out of reach of the grants on customer workloads.

## Rights

- Every operation is gated by one permission, the same on CLI, REST and GUI (`cli/src/rights.rs`, the access check's card): the REST API and the GUI run the same command, so the same check answers.

| operations | permission |
|---|---|
| list, show, check, inventory, capacity, events, search, report, advise, members, info, docs, config | read |
| drain host, undrain host, retire host | operate |
| add host, update host, remove host, define estate, delete estate | configure |
| create vm, create container | the member's own check (change): the call is handed to vvft or vcft |

- A call the caller's account may not make is refused with exit 3 before anything is done: no host is registered or changed, no member and no inventory asked.
- Proven with accounts of a test estate (the scenario `rights`: a viewer reads and is refused every change, an operator is refused the register, the administrator changes it); the REST API and the GUI are not run in it.
- The check is made where the estate enforces it (`AO_ACCESS_CLI=enforce`, the estate's `config/ao/access.env`); the accounts and roles are usrm's.
- The scope of a check is the family: a grant narrowed to one host, one platform or one label (`ao:vift:<object-kind>:<uri>`) is not read from the call yet.
- A drain's moves are vvft's operations: an approval by a second person for a workload labelled env=prod is asked there, not by the suite.
- Append-only records (events, the audit of power operations, runs) have no update and no delete.

## The boundaries

| Not in VIFT | Owner |
|---|---|
| VM and container backup, restore, recovery, archive, restore drills | prot |
| storage-consistency snapshots held during a pack | snap |
| discovery sweeps of unknown estates | disc |
| the asset register (hosts, VMs, system containers, registries as assets) | uasm, written through icas |
| cross-platform migration (V2V), container re-platforming | migr |
| running AO's own workloads, batch HPC jobs | wlen |
| guest patching and configuration | iclc |
| health checks, triggers, SLA | moni |
| metrics, logs, dashboards | obsv |
| delivery of notices | ntfr |
| workflows and schedules | wfen |
| Kubernetes cluster management | nobody — Kubernetes is a provider only; a node's pods are read through CRI |
| archive containers inside packages | ctnr |

## Diagrams

- Every picture is a view of the generated LikeC4 model (`aoex diag`), never a drawing: the context from `REPOS.toml`, `family-deps.yaml` and `supporting-products.yaml`, a card's steps from `specs/run/wf`.
- On the docs site a picture is live, and a card's steps are stepped through with Previous and Next under the picture; the Word and PDF twins print the same view.
- The same views joined with the estate disc discovered — the assets the family works on, by provider class — are the GUI's Diagrams window (`aoex diag refresh`).

<!-- diag:view fam_vift -->
![vift: context — the families it requires and runs, its engines and its supporting products](../diagrams/likec4/fam_vift.svg)

![aoex vift members: the steps of the card (flow)](../diagrams/likec4/flow_vift_members.svg)

![aoex vift check: the steps of the card (flow)](../diagrams/likec4/flow_vift_check.svg)

- The suite: its members and what they need outside it (C4).

<!-- diag:view suite_vift -->
![Suite vift — its members and what they need](../diagrams/likec4/suite_vift.svg)

- As a UML component: what it uses, what uses it, the daemons it ships.

<!-- diag:view uml_component_vift -->
![UML: vift — components](../diagrams/types/uml_component_vift.svg)

- A card as BPMN (a directed acyclic graph, DAG: no path comes back).

<!-- diag:view bpmn_vift_check -->
![BPMN: aoex vift check](../diagrams/types/bpmn_vift_check.svg)

- The member vcft: its context (C4).

<!-- diag:view fam_vcft -->
![vcft — FT Container virtualisation: context](../diagrams/likec4/fam_vcft.svg)

- The member vvft: its context (C4).

<!-- diag:view fam_vvft -->
![vvft — FT VM virtualisation: context](../diagrams/likec4/fam_vvft.svg)
