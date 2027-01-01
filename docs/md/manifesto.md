---
kind: manifesto
area: common
---

# The AO VM and Container Management Manifesto

*Virtual machines and containers, managed alike.*

`vift` is the AO FT virtualisation. Fault-tolerant (FT) means here: after a server failure the VM or container starts again on another server; its memory is lost, data on the shared storage stays, and there is a short interruption. AO does not take over the running state — decided: not offered. Its members hold the virtual machines (vvft) and the containers (vcft), and the suite holds what both share — the hosts under management, the object vocabulary and endpoint URIs, the platform clients that serve both, the combined estate view and the cross-member commands. It answers to the AO manifesto and to the suite creed. Doing its work, we have come to value:

- **One estate of workloads** over a console per platform
- **The host as the common ground** over two inventories of the same machine
- **The same commands for a VM and a container** over a dialect for each
- **Honest phases** over a command that pretends

## Propositions

- **1** A virtual machine and a container are both workloads on a host.
  - **1.1** They are started, stopped, snapshotted, moved and retired in the same words.
  - **1.2** Where they differ, the member says so; where they are alike, the suite says it once.
- **2** The suite keeps no VMs and no containers. vvft holds the one, vcft the other.
  - **2.1** The combined view reads both members; it copies neither.
- **3** The host is what both members share.
  - **3.1** A host is onboarded once, labelled once, and known to both.
  - **3.2** Drain and retire are planned across both members, so that nothing on a host is forgotten.
- **4** A platform that serves both members has one client, in the suite.
  - **4.1** Incus, Proxmox VE and the OCI distribution API are not written twice.
- **5** Capacity is read per host, across VMs and containers together.
- **6** Every action on a workload is an activity on the AO execution engines, with AO's rights, policies, notifications and audit.
- **7** A command that is not built says so, with its phase, and does nothing.
  - **7.1** The suite grows by phases; it never claims a phase it has not reached.

## Maxims

1. *Two inventories of one host are two opinions about it.*
2. *The workload forgotten on a drained host is found by the outage.*
