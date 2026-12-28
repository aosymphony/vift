---
kind: architecture
---

# vift architecture

## AO fault-tolerant virtualisation — the place in the suite, the crates, the objects, the boundaries

*Consumers: engineers, architects, technical reviewers*

## The place in the suite

- The suite vift holds what its members share: the hosts under management, the model and the endpoint URIs, the combined estate view, the cross-member commands.
- vvft holds the VM platform clients, VM templates, VM disk images, VM snapshots and standalone microVMs.
- vcft holds the OCI, system container, HPC and Wasm engine clients, the runtime classes, images, registries, signing, scanning and stacks.
- The suite calls its members through their commands (`aoex vvft`, `aoex vcft`) and installs them (`DEP_FAMILIES`); no member builds with a crate of the suite.
- A platform that serves both members has its client in a member: vcft's Proxmox VE client builds on vvft's transport and login (`vvft-remote`); for Incus each member has its own client; the OCI distribution client is vcft's.

## The crates

| Crate | Path | What |
|---|---|---|
| `vift-lib-core` | `lib/core` | the command table (`surface.rs`: every command, its help, flags and phase) and the commands every VIFT family shares — `info`, `docs`, `config`, `check` and the catalogued answer of a command not built yet |
| `aoex-vift` | `cli` | the command: its clap tree is built from the table; the shared parser of clap (policies, empty values, the access gate); `serve` through clap `command_spec::rest` |

- The table is the one definition: the man pages (`cli/man`), the CLI spec (`specs/run/cli/cli.yaml`) and the atomic cards (`specs/run/wf/atomic`) are generated from it.

## The objects

| Object | Identity | What it carries |
|---|---|---|
| host | `host:<name>` | a machine under management — bare metal or itself a VM — with its connections and labels; the asset itself is in asum, vift holds its management binding |
| platform or engine | `<scheme>://<host-or-endpoint>[/<scope>]` | a provider instance of a member: a hypervisor or VM platform (vvft), an OCI or system container engine (vcft) |
| workload (read-only union) | the member's URI | every VM and container of every registered platform, with its kind: vm · oci · system · sandbox · hpc · wasm |

- An object command names its object by its own word (`show platform --platform <uri>`, `create container --container <uri>`); the URI's scheme is the platform's or engine's kind, so no command has a `--kind`.
- `--source` appears only where a command has a direction (a template from a VM, an image copy).

## One provider, several users

- The client of a provider lives in exactly one place: the member whose purpose is to drive it; the suite has none. Incus is the exception: vvft drives its VMs and vcft its containers, each with its own client.
- Other families contribute their own parts (prot restore targets and drill sandboxes, snap snapshots, disc discoverers, extr extraction, wlen task runtimes) and build with that client crate.
- Workloads that belong to AO itself are marked (`ao.owner=<family>`, `ao.run=<id>`), listed read-only with their owner, and out of reach of the grants on customer workloads.

## Rights

- Every operation is gated by one permission, the same on CLI, REST and GUI: read, change, operate, configure, provider-admin, provider-operator, approve, and console for interactive access (operate until the console permission exists).
- The scope of a grant is `ao:vift:<object-kind>:<uri>`, so a grant can be narrowed to a host, a platform or a label.
- The suite's own commands need: read — `list`, `show`, `check`, `inventory`, `capacity`, `events`, `search`, `advise`, `report`, `members`, `info`, `docs`, `config`, `get`.
- operate — `drain host`, `undrain host`, `balance hosts`, `watch events`.
- change — `create placement-rule`, `delete placement-rule`, `set policy`, `delete policy`, `apply workloads` (each of its calls is the member's and checked there again); `create vm` and `create container` are handed to the member, which checks its own command (change).
- configure — `add host`, `update host`, `remove host`, `onboard host`, `retire host`, `define estate`, `delete estate`.
- Both syntax orders need the same (`host add` is `add host`); a command a member runs is checked again by the member with its own table.
- Destructive operations on workloads labelled env=prod need an approval by a second person.
- Append-only records (events, the audit of power operations, runs) have no update and no delete.

## The boundaries

| Not in VIFT | Owner |
|---|---|
| VM and container backup, restore, recovery, archive, restore drills | prot |
| storage-consistency snapshots held during a pack | snap |
| discovery sweeps of unknown estates | disc |
| the asset register (hosts, VMs, system containers, registries as assets) | asum, written through asim |
| cross-platform migration (V2V), container re-platforming | migr |
| running AO's own workloads, batch HPC jobs | wlen |
| guest patching and configuration | iclm |
| health checks, triggers, SLA | moni |
| metrics, logs, dashboards | obsv |
| delivery of notices | ntfr |
| workflows and schedules | wfen |
| Kubernetes cluster management | nobody — Kubernetes is a provider only; a node's pods are read through CRI |
| archive containers inside packages | pkct |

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
