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
| `add` | `host` | execute | Register a host under management: its address, its connections, its labels | P1 |
| `list` | `hosts` | execute | List the hosts under management | P1 |
| `show` | `host` | execute | One host: its connections, the platforms and engines on it, its labels | P1 |
| `update` | `host` | execute | Change a host's address, connections or labels | P1 |
| `remove` | `host` | execute | Take a host out of management (its workloads stay where they run) | P1 |
| `check` | `host` | execute | Check that a host answers on each of its connections | P1 |
| `list` | `platforms` | execute | List every platform and engine on every host, of both members | P1 |
| `show` | `platform` | execute | One platform or engine: its provider, its connection, its state | P1 |
| `inventory` |  | execute | Every VM and container on the registered platforms, live | P1 |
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
```

- `aoex vift members`, `capacity` and `search` answer today.
- `aoex vift inventory --host host:kvm1` answers "not built yet" with its phase and exits 2.

## The suite's compound cards (target)

- `host-onboard` — vift add host → vift check host → disc sweep of the host → icas ingest → vvft/vcft platform probe → moni check bind (P4).
- `host-retire` as a card — `drain host` → vift remove host → uasm retire (P4).

## The commands of the add-on vift.enterprise

- `drain host`, `undrain host`, `retire host`: [`hosts-and-estates.md`](hosts-and-estates.md).
- `advise placement`: the same document.
- `search estates`, `report estates`, `define estate`, `drop estate`, `list estates`: the same document.
