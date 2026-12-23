---
kind: overview
---

# VIFT master

## AO fault-tolerant virtualisation — The VM and container management suite: the hosts under management, the combined estate of VMs and containers, and its members vvft and vcft.

*Consumers: product management, sales engineering, operators, engineers new to vift*

## What it is

- VIFT manages the customer's virtual machines and containers across the platforms they run on, from one CLI, one REST API and one GUI, with AO's rights, policies, workflows, notifications and audit.
- The suite keeps no workloads of its own: its members hold them.
- vvft manages virtual machines on hypervisors and VM platforms.
- vcft manages OCI containers and pods, system containers, sandboxed and HPC containers, Wasm modules, and the images and registries they come from.
- The suite holds what both members share: the hosts under management, the object vocabulary and the endpoint URIs, the clients of platforms that serve both members (Incus, Proxmox VE, OCI distribution), the combined estate view and the cross-member commands.
- The suite installs both members (`DEP_FAMILIES="vvft vcft"`).
- Virtualisation is included in every product and suite installation: AO uses it itself, for its labs and its providers.

| classification | suite (vm and container) · members vvft (vm), vcft (container) |
|---|---|
| command | `aoex vift` (binary `aoex-vift`) |
| messages | `VIFT<NNNN><severity>` (`specs/msgs/messages.yaml`) |
| REST API | `aoex vift serve` — `/api/v1/vift` |
| GUI | the family's windows in the group Estate operations |
| members | vvft (VM management, discipline vm), vcft (container management, discipline container) |

## Where it stands

- Every vift command is built: the command, its catalogues, its REST API and its GUI; the host register is its own; `list platforms`, `inventory`, `search` and `capacity` read the estate's inventory; `events` merges the members' event records; the closed source build's drain, retire, balance and placement commands act through vvft and vcft; vift reaches no platform itself.
- A command not built would answer `VIFT1001E` "not built yet (phase Pn …)" and exit 2; it never pretends to have done something.
- `aoex vift info` lists every command and whether it is built.

| State | What | Commands |
|---|---|---|
| built | every command of the table ([`commands.md`](commands.md)) | 33 |

## Open source and closed source

- Open source: hosts, inventory, the combined estate view, events, the capacity read-out, the shared clients (Incus, Proxmox, OCI distribution).
- Closed source (`vift.enterprise`): host drain and retire across the members, placement rules, load balancing, search and reporting beyond one estate, placement advice.

## The documents

- [`architecture.md`](architecture.md) — the place in the suite, the crates, the objects, the boundaries.
- [`processing.md`](processing.md) — how a command is processed, step by step.
- [`assets.md`](assets.md) — what is managed and what is read and written.
- [`commands.md`](commands.md) — every command with its phase.
- [`configs.md`](configs.md) — the settings and the files.
- [`policies.md`](policies.md) — the parameter policies — sizes, image trust.
- [`providers.md`](providers.md) — the platforms and engines, their reach and phase.
- [`plans.md`](plans.md) — the plans and projects the commands stand in.
- [`schedules.md`](schedules.md) — when the commands run.
- [`results.md`](results.md) — what a run leaves behind.
- [`scripts.md`](scripts.md) — the shell entry point.
- [`gap-analysis.md`](gap-analysis.md) — the comparison with the competitors.
- [`why-we-win.md`](why-we-win.md) — the positioning.

## Diagrams

- The picture is a view of the generated LikeC4 model (`aoex diag`), never a drawing; the architecture page carries the family's other views.

![vift: context — the families it requires and runs, its engines and its supporting products](../diagrams/likec4/fam_vift.svg)
