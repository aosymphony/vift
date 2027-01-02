# vift — FT virtualisation, the suite

**The customer's virtual machines and containers, across the platforms they run on, from one command, one REST API and one GUI — and the members that hold them.** Fault-tolerant (FT) means here: after a server failure the VM or container starts again on another server; its memory is lost, data on the shared storage stays, and there is a short interruption. AO does not take over the running state — decided: not offered. Failover is set up per VM or container (Enterprise edition). VIFT is a suite: the VMs are vvft's, the containers vcft's; the suite holds what both share.

- Virtualisation is included in every product and suite installation: AO uses it itself, for its labs and its providers.

> **suite (vm and container)** · members **vvft** (vm), **vcft** (container) · surfaces: **CLI** (`aoex vift`) · **REST** (`aoex vift serve`, `/api/v1/vift`) · **GUI** (group Estate operations)

| member | what it holds | the command |
|---|---|---|
| [vvft](../vvft/README.md) — FT VM virtualisation | virtual machines on KVM/libvirt, VMware vSphere, Hyper-V, Proxmox VE and the other VM platforms | `aoex vvft` |
| [vcft](../vcft/README.md) — FT Container virtualisation | OCI containers and pods, system containers, sandboxed and HPC containers, Wasm modules, images, registries | `aoex vcft` |

## What the suite holds

- the hosts under management (`host:<name>`): their connections, their labels, the platforms and engines on them
- the object vocabulary and the endpoint URIs both members use
- the combined estate view: every VM and container, per host, with capacity and live state
- the cross-member commands: `create vm` and `create container` handed to the member, host drain and retire, placement rules (`vift.enterprise`)
- no platform client: each member drives its own platforms

## Where it stands

- The command, its catalogues, its REST API and its GUI windows; the hosts under management, the platforms and the combined inventory over the estate's inventory; it reaches no platform itself.
- All 33 commands are built; `events` shows the event records of both members in one stream.
- `aoex vift info` lists every command and whether it is built; [`docs/md/commands.md`](docs/md/commands.md) is the same table.

## The command

```
aoex vift add|show|update|remove|check host · list hosts
aoex vift create vm · create container
aoex vift list platforms · show platform
aoex vift inventory
aoex vift capacity
aoex vift events
aoex vift search
aoex vift members
aoex vift info
aoex vift docs
aoex vift config
aoex vift check
aoex vift set|get policy
aoex vift drain|undrain|retire host · balance hosts                        # vift.enterprise
aoex vift create|delete placement-rule · list placement-rules               # vift.enterprise
aoex vift check placement · advise placement                                # vift.enterprise
aoex vift define|delete estate · list estates · search estates · report estates   # vift.enterprise
aoex vift serve
```

## Open source and closed source

- Open source: hosts, inventory, the combined estate view, events, the capacity read-out, `create vm` and `create container` handed to the members.
- Closed source (`vift.enterprise`): host drain and retire across the members, placement rules, load balancing, search and reporting beyond one estate, placement advice.
- The licences: [`LICENSE`](LICENSE).

## Build and test

```sh
cargo build
cargo test
scripts/aoex.sh vift generate specs-cli     # specs/run/cli/cli.yaml from the command table
scripts/aoex.sh vift generate man           # cli/man
```

- The command table is `lib/core/src/surface.rs`; after a change regenerate the spec, the man pages and the atomic cards (`ao/scripts/build/gen-atomic-cards.py`, `gen-wf-scripts.py`).
- Local co-development builds against the sibling checkouts through a gitignored `.cargo/config.toml` `[patch]`.

## Documents

- [`docs/md/master.md`](docs/md/master.md)
- [`docs/md/architecture.md`](docs/md/architecture.md)
- [`docs/md/processing.md`](docs/md/processing.md)
- [`docs/md/assets.md`](docs/md/assets.md)
- [`docs/md/commands.md`](docs/md/commands.md)
- [`docs/md/configs.md`](docs/md/configs.md)
- [`docs/md/policies.md`](docs/md/policies.md)
- [`docs/md/providers.md`](docs/md/providers.md)
- [`docs/md/plans.md`](docs/md/plans.md)
- [`docs/md/schedules.md`](docs/md/schedules.md)
- [`docs/md/results.md`](docs/md/results.md)
- [`docs/md/scripts.md`](docs/md/scripts.md)

- The members, their commands by task and how they work together: [docs/md/suite.md](docs/md/suite.md).
