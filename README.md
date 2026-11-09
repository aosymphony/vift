# ao-vmcs — VM and container management, the suite

**The customer's virtual machines and containers, across the platforms they run on, from one command, one REST API and one GUI — and the members that hold them.** VMCS is a suite: the VMs are vmmg's, the containers csmg's; the suite holds what both share.

> **suite (vm and container)** · members **vmmg** (vm), **csmg** (container) · surfaces: **CLI** (`aoex vmcs`) · **REST** (`aoex vmcs serve`, `/api/v1/vmcs`) · **GUI** (group Estate operations)

| member | what it holds | the command |
|---|---|---|
| [ao-vmmg](../ao-vmmg/README.md) — VM management | virtual machines on KVM/libvirt, VMware vSphere, Hyper-V, Proxmox VE and the other VM platforms | `aoex vmmg` |
| [ao-csmg](../ao-csmg/README.md) — container management | OCI containers and pods, system containers, sandboxed and HPC containers, Wasm modules, images, registries | `aoex csmg` |

## What the suite holds

- the hosts under management (`host:<name>`): their connections, their labels, the platforms and engines on them
- the object vocabulary and the endpoint URIs both members use
- the clients of the platforms that serve both members: Incus, Proxmox VE, the OCI distribution API
- the combined estate view: every VM and container, per host, with capacity and live state
- the cross-member commands: host onboarding, drain and retire

## Where it stands

- Phase P0, the skeleton: the command, its catalogues, its REST API and its GUI windows; it manages nothing yet.
- 5 of 17 commands are built; every other one answers `VMCS1001E` "not built yet (phase Pn …)" and exits 2.
- `aoex vmcs info` lists every command with its phase; [`docs/md/commands.md`](docs/md/commands.md) is the same table.

## The command

```
aoex vmcs host add|list|show|update|remove|check
aoex vmcs platform list|show
aoex vmcs inventory
aoex vmcs capacity
aoex vmcs events
aoex vmcs search
aoex vmcs members
aoex vmcs info
aoex vmcs docs
aoex vmcs config
aoex vmcs check
aoex vmcs policy set|get
aoex vmcs serve
```

## The editions

- Community: hosts, inventory, the combined estate view, events, the capacity read-out, the shared clients (Incus, Proxmox, OCI distribution).
- Enterprise (`vmcs.enterprise`): host drain and retire across the members, search and reporting beyond one estate, placement advice.
- The licences: [`LICENSE`](LICENSE).

## Build and test

```sh
cargo build
cargo test
scripts/aoex.sh vmcs generate specs-cli     # specs/run/cli/cli.yaml from the command table
scripts/aoex.sh vmcs generate man           # cli/man
```

- The command table is `lib/core/src/surface.rs`; after a change regenerate the spec, the man pages and the atomic cards (`ao-ao/scripts/build/gen-atomic-cards.py`, `gen-wf-scripts.py`).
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
- [`docs/md/gap-analysis.md`](docs/md/gap-analysis.md)
- [`docs/md/why-we-win.md`](docs/md/why-we-win.md)
