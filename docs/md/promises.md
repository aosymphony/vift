---
kind: analysis
topic: promises
area: common
---

# AO VM and Container Management — the promise ledger

Every value, proposition and maxim of the vift manifesto, set against the code of ao-vift and its members ao-vvft and ao-vcft.

| no | promise | state | evidence | the work that keeps it |
|---|---|---|---|---|
| V1 | One estate of workloads over a console per platform | **not yet kept** | `aoex vift inventory` is in the command table (`lib/core/src/surface.rs`: `COMMANDS`, phase 1) and answers "not built yet"; no member lists a workload | gap-analysis V1, V2 (P1): the combined inventory over vvft and vcft |
| V2 | The host as the common ground over two inventories of the same machine | **not yet kept** | `add|show|update|remove|check host` and `list hosts` are phase 1 in `lib/core/src/surface.rs`; no host binding is stored | gap-analysis V3 (P1): the hosts under management as objects, bound to the uasm asset |
| V3 | The same verbs for a VM and a container over a dialect for each | **partly kept** | the members' command tables share start, stop, delete and snapshot create (`vvft/lib/core/src/surface.rs: VM_SUBS`, `vcft/lib/core/src/surface.rs: CONTAINER_SUBS`); a container has no move verb, and no verb executes yet | align the member verb sets (move and retire for containers); vvft M1 and vcft C1 (P1) |
| V4 | Honest phases over a command that pretends | **kept** | `lib/core/src/lib.rs: fn refuse_unbuilt` (message 1001, exit 2, nothing done); test `cli/tests/cli.rs: a_command_not_built_yet_is_refused_with_its_message` | — |
| 1 | A virtual machine and a container are both workloads on a host | **not yet kept** | only the `--kind vm · oci · system · sandbox · hpc · wasm` flag of the unbuilt `inventory` (`lib/core/src/surface.rs: KIND`); no shared workload model in code | gap-analysis V2 (P1): one workload model with kind, host, state, owner |
| 1.1 | They are started, stopped, snapshotted, moved and retired in the same words | **partly kept** | start, stop, snapshot create and delete exist in both member tables (`VM_SUBS`, `CONTAINER_SUBS`); a container has no move verb; nothing executes | vcft move verb; vvft M1, M3 and vcft C1 (P1) |
| 1.2 | Where they differ, the member says so; where they are alike, the suite says it once | **not yet kept** | the split is drawn in the command tables only: the suite holds host, inventory, capacity, events, search; none is built | gap-analysis V1–V6 (P1) |
| 2 | The suite keeps no VMs and no containers. vvft holds the one, vcft the other | **partly kept** | the suite holds no workload store (`lib/core/src/lib.rs` has none; `cli/src/main.rs: fn members` lists vvft and vcft, test `members_lists_vvft_and_vcft`); the members hold no workloads yet either | vvft M1 and vcft C1 (P1): the members' live workload state |
| 2.1 | The combined view reads both members; it copies neither | **not yet kept** | `inventory` is phase 1 | gap-analysis V2 (P1): the inventory reading both members live |
| 3 | The host is what both members share | **not yet kept** | the host commands are phase 1 (`lib/core/src/surface.rs`) | gap-analysis V3 (P1) |
| 3.1 | A host is onboarded once, labelled once, and known to both | **not yet kept** | `add host` is phase 1; no host-onboard card exists under `specs/run/wf` | gap-analysis V3 (P1) and V7 (P4): the host-onboard workflow |
| 3.2 | Drain and retire are planned across both members, so that nothing on a host is forgotten | **kept** (vift.enterprise) | `drain host` moves the VMs through vvft's `evacuate host` and names every workload that did not move with the reason, containers included; `retire host` is refused while the inventory lists a workload on the host (cl/vift `lib/enterprise`, tests `a_host_is_drained_through_the_members_and_retired_once_empty`, scenario `hosts-and-estates`) | an approval gate of its own (gap-analysis V8) |
| 4 | A platform that serves both members has one client, in the suite | **not yet kept** | the suite has only `lib/core`; no platform client exists | the shared clients in the suite (gap-analysis V1, P1) |
| 4.1 | Incus, Proxmox VE and the OCI distribution API are not written twice | **not yet kept** | no Incus, Proxmox VE or OCI distribution client in ao-vift, ao-vvft or ao-vcft | the Incus, Proxmox VE and OCI distribution clients in ao-vift (vvft M9, vcft C5, C10) |
| 5 | Capacity is read per host, across VMs and containers together | **partly kept** | `capacity` reads every node of the estate; hypervisors reached only over their API are not in it | gap-analysis V4 |
| 6 | Every action on a workload is an activity on the AO execution engines, with AO's rights, policies, notifications and audit | **partly kept** | every command has a generated atomic card run by wfen and placed by wlen (`specs/run/wf/atomic/*.yaml`); the fleet's `policy` and `serve` answer (tests `policy_is_the_fleets`, `serve_is_the_familys_rest_api`); no workload action is built, so none runs | gap-analysis V10 (P1): rights per operation and scope; the actions themselves (V1–V6) |
| 7 | A command that is not built says so, with its phase, and does nothing | **kept** | `lib/core/src/lib.rs: fn refuse_unbuilt`; test `cli/tests/cli.rs: a_command_not_built_yet_is_refused_with_its_message` | — |
| 7.1 | The suite grows by phases; it never claims a phase it has not reached | **kept** | `lib/core/src/lib.rs: fn info` lists every command with its phase (test `info_lists_every_command_with_its_phase`); `fn findings` refuses a phase the plan does not have | — |
| M1 | Two inventories of one host are two opinions about it | **not yet kept** | no host binding exists; uasm's asset is not yet referenced by vift | gap-analysis V3 (P1): the host binding on the one uasm asset |
| M2 | The workload forgotten on a drained host is found by the outage | **kept** (vift.enterprise) | the drain lists what stays on the host; `retire host` names every workload still there | — |

kept 3 · partly kept 4 · not yet kept 13
