---
kind: reference
topic: commands
---

# VIFT commands

## Every vift command — its purpose and its phase

*Consumers: operators, engineers, workflow authors*

- The table is generated from the command (`aoex vift info --output json`); `aoex vift <command> --help` gives each one's parameters.
- Phase P0 = built; a command of a later phase answers `VIFT1001E` "not built yet" and exits 2.
- Every command also takes `--policy <name>|none` (the fleet's parameter policies); `policy set | get` stores and reads them.
- `aoex vift serve` is the family's REST API (`/api/v1/vift`).

| Command | Sub-command | Group | Purpose | Phase |
|---|---|---|---|---|
| `host` | `add` | execute | Register a host under management: its address, its connections, its labels | P1 |
| `host` | `list` | execute | List the hosts under management | P1 |
| `host` | `show` | execute | One host: its connections, the platforms and engines on it, its labels | P1 |
| `host` | `update` | execute | Change a host's address, connections or labels | P1 |
| `host` | `remove` | execute | Take a host out of management (its workloads stay where they run) | P1 |
| `host` | `check` | execute | Check that a host answers on each of its connections | P1 |
| `platform` | `list` | execute | List every platform and engine on every host, of both members | P1 |
| `platform` | `show` | execute | One platform or engine: its provider, its connection, its state | P1 |
| `inventory` |  | execute | Every VM and container on the registered platforms, live | P1 |
| `capacity` |  | execute | Used and available CPU, memory and storage per host, VMs and containers together | P1 |
| `events` |  | execute | The merged live event stream of both members | P1 |
| `search` |  | execute | Find a VM or container by name, label, image or address across both members | P1 |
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
```

- `aoex vift members` answers today.
- `aoex vift inventory --host host:kvm1` answers "not built yet" with its phase and exits 2.

## The suite's compound cards (target)

- `host-onboard` — vift host add → vift host check → disc sweep of the host → icas ingest → vvft/vcft platform probe → moni check bind (P4).
- `host-drain` — vvft vm migrate every VM off → vcft stop or move the system containers → approve (P4).
- `host-retire` — host-drain → vift host remove → uasm retire (P4).
