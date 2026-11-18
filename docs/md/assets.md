---
kind: reference
---

# VIFT assets

## What vift manages, and what it reads and writes

*Consumers: engineers, operators, sales engineering*

## What it manages

| Object | Identity | What it carries |
|---|---|---|
| host | `host:<name>` | a machine under management — bare metal or itself a VM — with its connections and labels; the asset itself is in uasm, vift holds its management binding |
| platform or engine | `<scheme>://<host-or-endpoint>[/<scope>]` | a provider instance of a member: a hypervisor or VM platform (vvft), an OCI or system container engine (vcft) |
| workload (read-only union) | the member's URI | every VM and container of every registered platform, with its kind: vm · oci · system · sandbox · hpc · wasm |

## Which of them are assets

- Hosts, VMs, system containers and registries are assets in uasm, written through icas on create and delete and reconciled by disc sweeps.
- OCI containers and pods are not assets: they are ephemeral; the image and the stack are recorded instead, the running containers are a live view.

## What it reads and writes today

- Reads: its compiled catalogues (messages, settings, the command table), its documents (`$AO_HOME/vift/docs/md`, else the checkout's), its settings' environment files (`$AO_HOME/config/vift/`).
- Writes: its messages (the family's message file under `$AO_DATA`), the parameter policies set by `aoex vift policy set`, the REST server's run records.
- It touches no platform and no workload in this phase.
