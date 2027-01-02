---
kind: explanation
---

# Resource pools, quotas and tenants

A resource pool is an organisation's share of the estate: how many vCPUs, how much memory and storage, how many VMs and containers its workloads may have together, over every platform and engine.

## The rules

- An account sees and uses the pools of its own organisation. A pool of another organisation is answered as a pool that is not there — the same words as for a name nobody has.
- The estate's accounts (`vift.pools.estate-accounts`, default `aoadm,root`) see and use every pool.
- Two requests at the same moment never exceed a pool: a share is read, judged and written under the one lock of `vift/pools.json` in the estate store, for every node of the estate.
- A request above a limit is refused by name (`the pool lab would hold 9 vCPUs of 8`) and changes nothing.
- A pool may lie in another pool of the same organisation (`--parent`): what it holds counts in every pool above it.
- A workload has a share of one pool.
- A limit is never set below what the pool holds; a pool that holds a share or another pool is not deleted.
- A reservation never ends by itself. A create whose host was lost in the middle keeps its share: the pool is never exceeded by what may still come up. `aoex vift check pools` names it.

## A share

| Command | When | What |
|---|---|---|
| `aoex vift reserve share --pool lab --workload <uri> --kind vm --cpus 4 --memory 8GiB --storage 40GiB` | before the workload is made | the share is `reserved`, or refused |
| `aoex vift confirm share --workload <uri>` | the workload is there | the share is `held` |
| `aoex vift release share --workload <uri>` | it is deleted, or was not made | the share is back |

- A workload that has a share and is reserved again changes its share: an update to another size. A larger one that does not fit is refused and the old share stays.
- The members do all three for a workload whose label names a pool: `aoex vvft create vm … --label pool=lab`, `aoex vcft create container … --label pool=lab` reserve before anything is made, confirm when it is made and release when the create fails; `update vm --cpus | --memory` changes the share first and puts it back where the update fails; `delete vm` and `delete container` release. A dry run asks nothing and holds nothing.
- With `vift.pools.required` true the members ask for every new workload: a tenant's VM or container without the label is refused.
- A container's share is its limits (`--cpus`, `--memory`; left out, the command's defaults of 1 CPU and 1GiB count). A part of a CPU counts as a whole one.
- A member beside a suite of an older release (one that does not know `reserve share`) finds no pools there: a workload that names no pool is made as before, one that names a pool is refused — that pool cannot be asked.
- Not yet: a share for `import vm`, `update container`, stacks, pods, system containers and the VMs of platforms reached over their API.

## The pools

```
aoex vift create pool --name lab --organisation nokuma --cpus 32 --memory 128GiB --storage 2TiB --vms 20
aoex vift create pool --name lab-test --organisation nokuma --parent lab --cpus 8
aoex vift update pool --name lab --cpus 48
aoex vift list pools
aoex vift show pool --name lab
aoex vift check pools
aoex vift delete pool --name lab-test
```

- `check pools` finds: a pool above a limit, a share reserved for longer than `vift.pools.reservation` seconds and not confirmed, a held share whose workload the inventory does not list. Exit 1 when one is found. Where the inventory does not answer, that is said and nothing is guessed.

## Settings

| Setting | Default | What |
|---|---|---|
| `vift.pools.required` | `false` | `true`: an account that is none of the estate's makes a VM or a container in a pool only |
| `vift.pools.estate-accounts` | `aoadm,root` | the accounts that see and use every pool |
| `vift.pools.organisations` | empty | a file `account=organisation` for an estate without the account plane; empty = usrm's organisation of the account |
| `vift.pools.reservation` | `900` | after how many seconds `check pools` names a share that is reserved and not confirmed |

## What it is not

- A pool counts what was asked through it. A workload made on a platform's own console is not counted; the inventory's organisation scope (`estm.scope.listings`) decides who sees it.
- A pool reserves no room on a host: whether a host has room is the capacity's (`aoex vift capacity`) and the placement's.
- The class quota of vvft (`vvft.class.<class>.quota`) stays: it limits an owner's VMs of one class; a pool limits an organisation's VMs and containers together.
