---
kind: reference
topic: commands
---

# VIFT commands

## Every vift command — its purpose and its phase

*Consumers: operators, engineers, workflow authors*

- The table is generated from the command (`aoex vift info --output json`); `aoex vift <command> --help` gives each one's parameters.
- Phase P0 = built; a command of a later phase answers `VIFT1001E` "not built yet" and exits 2.
- Every command also takes `--policy <name>|none` (the fleet's parameter policies); `set | get policy` stores and reads them.
- `aoex vift serve` is the family's REST API (`/api/v1/vift`).

| Command | Sub-command | Group | Purpose | Phase |
|---|---|---|---|---|
| `add` | `host` | execute | Register a host under management: its address, its connections, its labels | P0 |
| `list` | `hosts` | execute | List the hosts under management | P0 |
| `show` | `host` | execute | One host: its connections, the platforms and engines on it, its labels | P0 |
| `update` | `host` | execute | Change a host's address, connections or labels | P0 |
| `remove` | `host` | execute | Take a host out of management (its workloads stay where they run) | P0 |
| `check` | `host` | execute | Check that a host answers on each of its connections | P0 |
| `list` | `platforms` | execute | List every platform and engine on every host, of both members | P0 |
| `show` | `platform` | execute | One platform or engine: its provider, its connection, its state | P0 |
| `inventory` |  | execute | Every VM and container of the estate, in one list, filtered by host, label, kind, state and owner (the inventory's `aoex invt list workloads`) | P0 |
| `create` | `vm` | execute | Create a VM on a platform — handed to `aoex vvft create vm` with the same parameters | P0 |
| `create` | `container` | execute | Create a container on an engine — handed to `aoex vcft create container` with the same parameters | P0 |
| `capacity` |  | execute | CPU, memory and storage per node: what it has, what its VMs are given, what is free (the inventory's `aoex invt list capacity`) | P0 |
| `events` |  | execute | The merged live event stream of both members | P1 |
| `search` |  | execute | Find VMs and containers by name, label, image, port or node, in one list (the inventory's `aoex invt list workloads`) | P0 |
| `members` |  | execute | The members of the suite, their editions, and whether each is installed here | P0 |
| `info` |  | execute | What vift is, and which of its commands are built | P0 |
| `docs` |  | execute | The documents of vift, or one of them | P0 |
| `config` |  | execute | The settings of vift and the value each has here | P0 |
| `check` |  | execute | The self-test: the message catalogue, the settings and the command table agree | P0 |
| `policy` | `set`, `get` | govern | the fleet's parameter policies (ao-clap) | P0 |
| `serve` | | — | the REST API of vift (ao-clap) | P0 |

## Examples

```sh
aoex vift info
aoex vift members
aoex vift inventory --host host:kvm1 --kind vm
aoex vift capacity
aoex vift search --text 'nginx ao02'
aoex vift create vm --target libvirt:///system/web-01 --image vmimage://libvirt:///system/default/rhel-10.qcow2 --cpus 2 --memory 4GiB --cpu-priority high
aoex vift create container --target podman:///user/web --image docker.io/library/nginx:1.27 --read-only on --cap-drop all
```

- `aoex vift members`, `capacity` and `search` answer today.
- `aoex vift create vm` and `create container` ask for the platform (`--target <platform-uri>/<name>`) and hand the call to vvft or vcft as it was given: the same parameters, checks, refusals and dry run; a container engine for a VM, or a VM platform for a container, is refused by name.
- The suite's window has the same entry: ✚ New VM and ✚ New container open the member's own form.
- `aoex vift add host --name kvm1 --address root@kvm1.example --connection kvm1-libvirt --label env=prod` registers a host; `update host` changes it (`--label site=` takes a label away), `remove host` is refused while the inventory lists workloads on it (`--force`: they stay where they run).
- The host register is `$AO_DATA/vift/hosts.json`; a host is named `host:<name>` or `<name>`.
- `aoex vift show host --name kvm1` lists the platforms and engines on the host: those whose node is the host, whose URI names the host or its address, or that are one of its connections.
- `aoex vift check host --name kvm1` opens one TCP connection to the host's address (settings `vift.hosts.check-port`, `vift.hosts.check-timeout`) and reads each connection's state from the inventory; it exits 1 and names what does not answer.
- `aoex vift list platforms` and `show platform --target <uri|name>` read the inventory's platforms of both members (`aoex invt list platforms`).
- `aoex vift inventory --host host:kvm1 --kind vm --state running --owner customer` filters the inventory's workloads; `--owner ao` keeps the classes infra and service.
- `aoex vift events` answers "not built yet" with its phase and exits 2.

## The suite's compound cards (target)

- `host-onboard` — vift add host → vift check host → disc sweep of the host → icas ingest → vvft/vcft platform probe → moni check bind (P4).
- `host-retire` as a card — `drain host` → vift remove host → uasm retire (P4).

## The commands of the add-on vift.enterprise

- `drain host`, `undrain host`, `retire host`: [`hosts-and-estates.md`](hosts-and-estates.md).
- `advise placement`: the same document.
- `search estates`, `report estates`, `define estate`, `drop estate`, `list estates`: the same document.
