---
kind: positioning
---

# VIFT — Why We Win

*The VM and container management suite: the hosts under management, the combined estate of VMs and containers, and its members vvft and vcft. The positioning; the gap analysis says for each claim what is built and what is not.*

*Companion to [gap-analysis.md](./gap-analysis.md).*

- *Consumers: sales, sales engineering, partners, product management.*

## The claims

- VMs and containers of every platform in one estate view, per host, with capacity and live state.
- Hosts under management as objects shared by both members: one host registered once.
- The suite composes AO's other products — protection, discovery, monitoring, notifications — instead of re-implementing them.

## The claims by row

Each claim with the rows of [gap-analysis.md](./gap-analysis.md) that carry it, what vift is graded there, and how the compared products stand on the row.

| Claim | Rows | vift | The compared products |
|---|---|---|---|
| VMs and containers of every platform in one estate view | V1, V2 | V1 partial (one list of both members; the platforms are the members'), V2 full | one surface over several vendors' platforms: missing in vCenter and Proxmox VE, partial in HPE Morpheus, Rancher and Portainer (R1); one inventory of VMs and containers: full‡ in Proxmox VE and OpenShift, partial in vCenter, missing‡ in Portainer (R20) |
| … per host, with capacity | V4 | full: the own nodes measured, the hosts reached over a platform's API as the platform says them | full in vCenter, full‡ in Proxmox VE, Prism, OpenShift and Rancher (R10): no lead, parity |
| … and live state | V5, V6 | V5 partial (the members' event records in one order of time), V6 full (search by name, label, image, port, address) | full‡ in Proxmox VE and OpenShift (R21) |
| Hosts under management as objects shared by both members | V3, V7, V8 | V3 partial, V7 missing (no onboarding workflow), V8 full (drain and retire with an approval) | the host lifecycle is full in every VM product compared (R13); an approval by a second person is in none of the products themselves (R23) |
| AO's own workloads marked, not hidden | V9 | full: every row says whose it is, by its owner field | to verify |
| Placement rules, advice and load balancing | V12, V14, V15 | V12 full, V14 partial (a failover and a create by hand do not ask the rules), V15 full | placement rules full in every VM product compared (R11), load balancing full in vCenter, Proxmox VE, Prism and OpenShift (R12) |
| Several estates searched and reported together | V13 | full | full in Prism, Rancher and Portainer, full‡ in vCenter (R22) |
| The suite composes AO's other products | S5 of the suite's analysis | backup through prot, the BMC client of prvd, the inventory of estm, the asset of asum | not a row of the comparison |

- Where vift leads: an approval by a second person on a production host in the product itself (V8), and AO's own workloads listed with their owner (V9).
- Where vift is behind: host onboarding is proven against a stand-in only (V7), grants narrowed to a host, a platform or a label are not proven for the suite's own commands (V10), desired-state apply (V11).
- A grade with ‡ rests on the vendor's documented scope and was not checked again; no product was installed or tried.

## Where it stands

- Every vift command is built: the hosts under management, the platforms, the combined inventory, search, capacity and the merged events of both members ([`commands.md`](commands.md)).
- The closed source build drains, retires and balances hosts through vvft and vcft, with placement rules and advice, and searches and reports across estates ([`hosts-and-estates.md`](hosts-and-estates.md)).
- vift reaches no platform itself: the platforms are managed by its members vvft and vcft.
