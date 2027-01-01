---
kind: explanation
---

# Drain and retire a host, placement rules, load balancing, placement advice, several estates (the add-on vift.enterprise)

These commands come with the add-on `vift.enterprise` (edition Enterprise).
Without the add-on each answers `E501 not_in_edition`; the open suite (inventory, search, capacity, members) works as before.
vift reaches its members and the inventory through their own commands (`aoex vvft …`, `aoex estm …`); it never acts on a host itself.

## Drain a host

```sh
aoex vift drain host --name host:kvm1 --dry-run true
aoex vift drain host --name host:kvm1 --copy-storage true
aoex vift drain host --name host:kvm1 --to host:kvm2
```

- The workloads on the host and the room on the others come from the estate inventory (`aoex estm list workloads`, `aoex estm list capacity`).
- The host is held first: vvft keeps it in maintenance (`aoex vvft update host --maintenance on`), and it is draining in vift's record (`vift/enterprise.json` in the estate store, the same for every node; `$AO_DATA/vift` on a node without one): nothing of this suite brings a workload there.
- A host without VMs that vvft does not know is held in vift's record alone.
- Then each workload that runs there moves, the largest first.
- A VM moves through `aoex vvft migrate vm`: live, where its platform can.
- A container moves through `aoex vcft migrate container`, a pod with its containers through `aoex vcft migrate pod`: made on the other host, stopped here, started there.
- Each goes to the host that breaks the fewest should rules and is the least loaded after it, among those in service, with the memory for it (the reserve `vift.placement.memory-reserve` left free) and that no must rule forbids.
- The member checks every move before it is made (its own dry run); where it refuses, the next host is asked.
- `--to` names the one host for everything. A host the inventory has no numbers of is left to the member's checks.
- `--copy-storage` copies what lies on the host's own disks: a VM's local disks, a container's volumes.
- `--discard-changes` lets a container go that wrote into its own layer; without it the container stays and the paths are named.
- What stays is listed with the reason: every host's refusal, AO's own containers (their family moves them), what does not run (`--stopped` moves it too), a move that failed.
- A move that fails leaves the workload where it ran, is not tried on another host, and ends the command with exit 1 after the other workloads.
- One drain or balance runs at a time.
- A host the inventory could not collect, or whose last collection is stale, is not taken as empty: `drain host` and `retire host` refuse it and say why.
- A pod counts with the CPUs and the memory of all its containers.
- `--dry-run` names each move and the command that would make it, and keeps nothing.
- A retired host is not drained again.

## Four eyes

- Draining, retiring or balancing a host labelled `env=prod` (`aoex vift update host --label env=prod`) runs with an approval only; a balance of every host does as soon as one of them is.
- A dry run changes nothing and needs none.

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

## Placement rules

```sh
aoex vift create placement-rule --name web --rule apart --workload "web*"
aoex vift create placement-rule --name shop --rule together --workload app=shop --strength should
aoex vift create placement-rule --name oracle --rule on --workload "ora*" --host host:kvm1 --host host:kvm2
aoex vift list placement-rules
aoex vift check placement
aoex vift delete placement-rule --name web
```

| `--rule` | What it says |
|---|---|
| `apart` | each of the workloads is on another host |
| `together` | all of them are on one host |
| `on` | they run on the named hosts only |
| `off` | they never run on the named hosts |

- A workload is named by its name (`*` stands for any characters) or by a label (`k=v`); VMs, containers and pods alike.
- `must` (the default): no move of this suite breaks it. `should`: it is kept where another host does.
- A rule moves nothing by itself: making it says what breaks it now, `check placement` says so at any time (exit 1 when a must rule does not hold), `balance hosts` mends it.
- `drain host`, `balance hosts` and `advise placement` keep the rules. A VM created, started or moved by hand, and a failover, do not ask them: `check placement` names what that broke.
- The workloads that stay together leave a drained host one after the other, the later ones to the host of the first.

## Balance the hosts

```sh
aoex vift balance hosts --dry-run true
aoex vift balance hosts --limit 3
aoex vift balance hosts --host host:kvm1 --host host:kvm2 --threshold 10
```

- A host's load is the fuller of its vCPUs and its memory, in percent, from the inventory's capacity.
- First the moves that mend a broken rule: must before should, the smallest workload first.
- Then, while the most and the least loaded host lie further apart than the threshold (`vift.balance.threshold`), the one move that evens them most; a move that gains less than one point is not made.
- A moved VM takes its memory along, and its share of the vCPUs its host's VMs keep busy.
- Each move is checked by its member first; one it refuses is listed with the reason, and another is looked for.
- A workload moves once in a run. A run makes at most `vift.balance.limit` moves (`--limit`); the next run goes on.
- A move that fails ends the run with exit 1: the moves after it were planned on it.
- VMs only, unless `--kind container` or `--kind pod` says more: a VM moves live, a container is stopped and started.
- AO's own workloads, draining and retired hosts, and hosts whose inventory is stale are left alone; such a host is named.
- A run plans with what the inventory last collected: let the collectors come round (`estm` collect interval) between two runs.
- A regular balance is a schedule with this command.

## Placement advice

```sh
aoex vift advise placement --cpus 4 --memory 16GiB
aoex vift advise placement --memory 2GiB --kind container --output json
```

- The hosts come from the inventory's capacity (`aoex estm list capacity`).
- A host fits when its free vCPUs and its free memory hold the workload.
- The fitting hosts are ranked by the memory left after the workload, then by the vCPUs left.
- Every host has its reasons: vCPUs and memory left after it, the VMs and containers on it now.
- A host that does not fit is listed with why: too few vCPUs, too little memory, draining or retired, its inventory stale.
- `--memory` takes a unit (`16GiB`, `512MiB`); a bare number is refused.
- `--cpus` defaults to 1, `--kind` to vm.
- `--name` and `--label` say what the workload will be called: a host a must rule forbids does not fit, one that breaks a should rule ranks behind the others.

## Several estates

```sh
aoex vift define estate --name fra --via "ssh ops@fra-node1 aoex"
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

- Unit tests in `cl/vift/lib/enterprise` against a stand-in `aoex` that answers the inventory's and the members' JSON and records every call; a scratch AO_DATA; never a host.
- The balance on random estates: every run ends, no must rule is left broken, no host is filled past its reserve.
- The binary's four eyes against a stand-in usrm (`cl/vift/cli/tests/binary.rs`).
- The scenario `hosts-and-estates` runs the commands against the stand-in (`specs/test/cli/fixtures/stand-in-aoex.sh`).
