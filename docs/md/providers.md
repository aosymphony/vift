---
kind: reference
topic: providers
---

# VIFT providers

*What the suite reaches itself, and which member holds the client of a platform. vift has no platform client: the VM platforms are vvft's, the container engines and registries vcft's.*

## The rules

- One provider id, several parts, one client: the family whose purpose is to drive a platform owns its client; other families contribute their own parts under the same provider id.
- A provider's state: `running` · `stopped` · `not installed` from its probes, `unknown` when a probe cannot answer; the cheap probes are polled, the slow `status` never.
- A provider declared without client code is shown greyed, with no buttons.
- What each client does and what it was tested on is in the member's own document: [vvft](../../../vvft/docs/md/providers.md), [vcft](../../../vcft/docs/md/providers.md).

## The providers

| Provider | Reach | Licence | Where the client is |
|---|---|---|---|
| Incus / LXD | REST over unix socket / HTTPS (client certificate) | open | vvft (Incus VMs) and vcft (system containers), each its own |
| Proxmox VE | REST `/api2/json` (API token) | open (AGPL) | vvft (QEMU VMs); vcft (LXC) builds on vvft's transport and login |
| OCI distribution registries | OCI distribution API | open / commercial | vcft (images) |
| a host under management | one TCP connection to its address (`vift check host`); no login | — | vift |

## Tests

- vift's own tests run its commands against a stand-in `aoex` and a scratch `$AO_DATA`; they reach no platform.
- Each client is tested in its member.
