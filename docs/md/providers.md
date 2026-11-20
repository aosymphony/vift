---
kind: reference
topic: providers
---

# VIFT providers

*The platforms and engines AO fault-tolerant virtualisation works with, how it reaches them and the phase that builds each client. No client is built yet; each provider is declared, not runnable.*

## The rules

- One provider id, several parts, one client: the family whose purpose is to drive a platform owns its client; other families contribute their own parts under the same provider id.
- A provider's state: `running` · `stopped` · `not installed` from its probes, `unknown` when a probe cannot answer; the cheap probes are polled, the slow `status` never.
- A provider declared without client code is shown greyed, with no buttons.

## The providers

| Provider | Reach | Licence | Phase | Also used by (same client) |
|---|---|---|---|---|
| Incus / LXD | REST over unix socket / HTTPS (client certificate) | open | P2 | vvft (Incus VMs), vcft (system containers) — client in vift |
| Proxmox VE | REST `/api2/json` (API token) | open (AGPL) | P2 | vvft (QEMU VMs), vcft (LXC) — client in vift |
| OCI distribution registries | OCI distribution API (Harbor, Quay, Docker Hub, GHCR, Artifactory, Nexus, Zot, distribution, ECR/ACR/GCR) | open / commercial | P1 | vcft (images), vvft (KubeVirt containerDisk, OCI-packaged VM templates) |
| host connectivity (ssh, WinRM) | ssh, WinRM | open | P1 | both members, `vift check host` |

## Tests (target)

- Every provider: API-stub tests (recorded responses or a local stub server), command-line checks for CLI providers.
- Live only on free systems on the test host: podman, libvirt's mock driver `test:///default`, systemd-nspawn; LXC, Incus, Apptainer, wasmtime after installing them.
