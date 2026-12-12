# Drain and retire a host, placement advice, several estates (the add-on vift.enterprise)

These commands come with the add-on `vift.enterprise` (edition Enterprise).
Without the add-on each answers `E501 not_in_edition`; the open suite (inventory, search, capacity, members) works as before.
vift reaches its members and the inventory through their own commands (`aoex vvft …`, `aoex invt …`); it never acts on a host itself.

## Drain a host

```sh
aoex vift drain host --name host:kvm1 --dry-run
aoex vift drain host --name host:kvm1
aoex vift drain host --name host:kvm1 --to host:kvm2
```

- The workloads on the host come from the estate inventory (`aoex invt list workloads`).
- The VMs move as `aoex vvft evacuate host --maintenance on` moves them: live where the platform can, each to the host of its cluster with the most room, or to `--to`.
- vvft holds the host in maintenance: no VM comes onto it.
- A VM vvft did not move is listed with vvft's reason (shut off, local disks without `--copy-storage`, its class, a failed move).
- A container is not moved: it is listed with its engine, for its owner or its orchestrator to start on another host.
- The host is draining in vift's record (`$AO_DATA/vift/enterprise.json`): `advise placement` never proposes it.
- `--dry-run` asks vvft for its own dry run and keeps nothing.
- A retired host is not drained again.

## Take a host back

```sh
aoex vift undrain host --name host:kvm1
```

- vvft releases the host from maintenance (`aoex vvft update host --maintenance off`) and vift's record lets it go.
- A retired host does not come back.

## Retire a host

```sh
aoex vift retire host --name host:kvm1
```

- Only a drained host is retired.
- Refused while the inventory lists a workload on the host: the answer names each one.
- A retired host takes nothing new for good.

## Placement advice

```sh
aoex vift advise placement --cpus 4 --memory 16GiB
aoex vift advise placement --memory 2GiB --kind container --output json
```

- The hosts come from the inventory's capacity (`aoex invt list capacity`).
- A host fits when its free vCPUs and its free memory hold the workload.
- The fitting hosts are ranked by the memory left after the workload, then by the vCPUs left.
- Every host has its reasons: vCPUs and memory left after it, the VMs and containers on it now.
- A host that does not fit is listed with why: too few vCPUs, too little memory, draining or retired, its inventory stale.
- `--memory` takes a unit (`16GiB`, `512MiB`); a bare number is refused.
- `--cpus` defaults to 1, `--kind` to vm.

## Several estates

```sh
aoex vift define estate --name fra --via "ssh aoops@fra-ao01 aoex"
aoex vift list estates
aoex vift search estates --text web
aoex vift report estates --estate here --estate fra
aoex vift delete estate --name fra
```

- An estate is a name and the words that run its `aoex`; `here` is this estate.
- `search estates` asks every estate the inventory's search; each row carries its estate.
- `report estates` gives per estate: hosts, VMs, containers, vCPUs and memory with what is free, and the hosts drained or retired.
- An estate that does not answer is named with the reason; the others are still shown.
- `--estate` (repeatable) limits both to the estates named.
- `list estates` also lists this estate's drained and retired hosts.

## The GUI

Estate ▸ Governance ▸ Hosts drained or retired, and Estates: the lists, and a form for each command whose fields are the command's flags.

## Tests

- Unit tests in `cl/vift/lib/enterprise` against a stand-in `aoex` that answers the inventory's and vvft's JSON and records every call; a scratch AO_DATA; never a host.
- The scenario `hosts-and-estates` runs the commands against the stand-in (`specs/test/cli/fixtures/stand-in-aoex.sh`).
