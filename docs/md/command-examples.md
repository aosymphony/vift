---
kind: reference
title: VIFT — examples of every command
---

# VIFT: examples of every command

45 commands, 116 examples. Find the task in the list, copy the call, change the names.

Names, paths and addresses are examples (`example.com`, `192.0.2.x`, `/srv/demo`). A secret is always a reference (`safe://…`, `file:…`, `env:…`), never a value.

What stands behind an example:

- **tested in** a scenario: the test suite runs a call with these parameters; names and paths are replaced here. *Needs the real system* means the scenario runs only where that system is present.
- **checked against the command's parameters**: every name and value is accepted, but nobody ran this call in a test.

Every parameter of a command: `aoex vift <command> --help`. The tests: [`tests.md`](tests.md).

## Find a task

**Look** (see, changing nothing)

| You want to | Command |
|---|---|
| Where a new VM or container fits best | [`advise placement`](#vift-advise-placement) |
| List the estates search and report reach, and the hosts drained or retired here | [`list estates`](#vift-list-estates) |
| Find VMs and containers in several estates at once, each row with its estate | [`search estates`](#vift-search-estates) |
| Per estate and host | [`report estates`](#vift-report-estates) |
| Follow every platform's and engine's own events at once | [`watch events`](#vift-watch-events) |
| The events of both members in one stream | [`events`](#vift-events) |
| List the hosts under management | [`list hosts`](#vift-list-hosts) |
| One host: its connections, the platforms and engines on it, its labels | [`show host`](#vift-show-host) |
| List the placement rules | [`list placement-rules`](#vift-list-placement-rules) |
| List every platform and engine on every host, of both members | [`list platforms`](#vift-list-platforms) |
| One platform or engine | [`show platform`](#vift-show-platform) |
| List the resource pools the account sees, with what each holds of its limits | [`list pools`](#vift-list-pools) |
| One resource pool | [`show pool`](#vift-show-pool) |
| Find VMs and containers by name, label, image, port, address or node, in one list | [`search`](#vift-search) |
| What vift is, and which of its commands are built | [`info`](#vift-info) |
| CPU, memory and storage per host | [`capacity`](#vift-capacity) |
| Every VM and container of the estate, in one list, filtered by host, label, kind, state and owner | [`inventory`](#vift-inventory) |
| The members of the suite, the open and the closed source part of each, and whether each is installed here | [`members`](#vift-members) |

**Check** (judge whether it is right)

| You want to | Command |
|---|---|
| Check that a host answers on each of its connections | [`check host`](#vift-check-host) |
| Check that every placement rule holds where everything runs now | [`check placement`](#vift-check-placement) |
| Check the resource pools | [`check pools`](#vift-check-pools) |
| The self-test | [`check`](#vift-check) |

**Run** (start or steer work)

| You want to | Command |
|---|---|
| Empty a host: its VMs, containers and pods move to other hosts, what cannot move is listed with the reason | [`drain host`](#vift-drain-host) |
| Take a drained host back | [`undrain host`](#vift-undrain-host) |
| Move workloads until the placement rules hold and no host is much more loaded than another | [`balance hosts`](#vift-balance-hosts) |
| Bring VMs and containers to the state a file describes | [`apply workloads`](#vift-apply-workloads) |

**Make & delete** (AO makes something new, or deletes it)

| You want to | Command |
|---|---|
| Create a container on an engine | [`create container`](#vift-create-container) |
| Delete an estate | [`delete estate`](#vift-delete-estate) |
| Name another estate and how its aoex is reached, for search and report across estates | [`define estate`](#vift-define-estate) |
| Say which workloads stay apart or together, or which hosts they run on or keep off | [`create placement-rule`](#vift-create-placement-rule) |
| Delete a placement rule | [`delete placement-rule`](#vift-delete-placement-rule) |
| Make a resource pool | [`create pool`](#vift-create-pool) |
| Delete a resource pool that holds no share and no other pool | [`delete pool`](#vift-delete-pool) |
| Create a VM on a platform | [`create vm`](#vift-create-vm) |

**Add & remove** (an existing thing in or out of a list)

| You want to | Command |
|---|---|
| Register a host under management | [`add host`](#vift-add-host) |
| Take a host out of management | [`remove host`](#vift-remove-host) |
| Take a host under management in one run | [`onboard host`](#vift-onboard-host) |

**Change** (change something that exists)

| You want to | Command |
|---|---|
| Change a host's address, connections or labels | [`update host`](#vift-update-host) |
| Change a resource pool's limits | [`update pool`](#vift-update-pool) |
| Take a workload's share of a pool before it is made | [`reserve share`](#vift-reserve-share) |

**Decide** (approve, sign, hand over)

| You want to | Command |
|---|---|
| Say that a workload with a reserved share is there | [`confirm share`](#vift-confirm-share) |

**Keep & clean** (keep or clear old data)

| You want to | Command |
|---|---|
| Retire a drained host | [`retire host`](#vift-retire-host) |
| Give a workload's share back to its pool | [`release share`](#vift-release-share) |

**Settings & reference** (read or set the setup)

| You want to | Command |
|---|---|
| The settings of vift and the value each has here | [`config`](#vift-config) |
| The documents of vift, or one of them | [`docs`](#vift-docs) |

## Look

### vift advise placement

**Where a new VM or container fits best**

```sh
aoex vift advise placement --memory 16GiB
```

Result: The hosts from the best to the worst, each with its reasons. Checked against the command's parameters.

**The answer as JSON, for a script; the vCPUs the workload needs**

```sh
aoex vift advise placement --cpus 4 --memory 16GiB --output json
```

Shows: `--cpus`, `--output json`. Tested in [`hosts-and-estates`](../../specs/test/cli/wf/hosts-and-estates.yaml).

**Kind: vm · container**

```sh
aoex vift advise placement --memory 2GiB --kind container --output json
```

Shows: `--kind`. Checked against the command's parameters.

### vift list estates

**List the estates search and report reach, and the hosts drained or retired here**

```sh
aoex vift list estates
```

Result: One row per estate. Without the closed edition: E501 `not_in_edition`. Tested in [`hosts-and-estates`](../../specs/test/cli/wf/hosts-and-estates.yaml).

**The answer as JSON, for a script**

```sh
aoex vift list estates --output json
```

Shows: `--output json`. Tested in [`hosts-and-estates`](../../specs/test/cli/wf/hosts-and-estates.yaml).

### vift search estates

**Find VMs and containers in several estates at once, each row with its estate**

```sh
aoex vift search estates --text web
```

Result: One row per VM or container with its estate. Without the closed edition: E501 `not_in_edition`. Checked against the command's parameters.

**The answer as JSON, for a script**

```sh
aoex vift search estates --text web --output json
```

Shows: `--output json`. Tested in [`hosts-and-estates`](../../specs/test/cli/wf/hosts-and-estates.yaml).

### vift report estates

**Per estate and host**

```sh
aoex vift report estates
```

Result: One row per estate and host: VMs, containers, capacity. Without the closed edition: E501 `not_in_edition`. Checked against the command's parameters.

**The answer as JSON, for a script; only this estate**

```sh
aoex vift report estates --estate here --output json
```

Shows: `--estate`, `--output json`. Tested in [`hosts-and-estates`](../../specs/test/cli/wf/hosts-and-estates.yaml).

### vift watch events

**Follow every platform's and engine's own events at once**

```sh
aoex vift watch events --duration soon
```

Shows: `--duration`. Result: JSON; its fields include `followed`, `watchers[].followed`. Tested in [`watch-events`](../../specs/test/cli/wf/watch-events.yaml).

**The answer as JSON, for a script**

```sh
aoex vift watch events --duration 1s --output json
```

Shows: `--output json`. Result: JSON with `followed` = `2`, `not_followed` = `1`, `watchers.0.followed` = `true`. Tested in [`watch-events`](../../specs/test/cli/wf/watch-events.yaml).

**On another host**

```sh
aoex vift watch events --host host:pve1
```

Shows: `--host`. Result: JSON; its fields include `followed`, `watchers[].followed`. Tested in [`watch-events`](../../specs/test/cli/wf/watch-events.yaml).

### vift events

**The events of both members in one stream**

```sh
aoex vift events
```

Result: JSON; its fields include `folded`, `rules`, `correlated[].rule`, `notified`, `correlated[].count`. Tested in [`events`](../../specs/test/cli/wf/events.yaml).

**The correlated events instead of the single ones; the answer as JSON, for a script**

```sh
aoex vift events --correlate true --window 30s --output json
```

Shows: `--correlate true`, `--window`, `--output json`. Result: JSON with `folded` = `0`. Tested in [`events-correlated`](../../specs/test/cli/wf/events-correlated.yaml).

**Keep the stream open and print each event as it comes; with --follow true**

```sh
aoex vift events --follow true --duration 1s --limit 1 --output json
```

Shows: `--follow true`, `--duration`, `--limit`. Result: JSON with `member` = `vcft`. Tested in [`events`](../../specs/test/cli/wf/events.yaml).

**On another host**

```sh
aoex vift events --host pve1 --output json
```

Shows: `--host`. Result: JSON with `events.0.command` = `start`. Tested in [`events`](../../specs/test/cli/wf/events.yaml).

**Member: only the members' own operations; platform: only what the platforms and engines**

```sh
aoex vift events --source member --output json
```

Shows: `--source`. Result: JSON with `events.0.source` = `member`. Tested in [`watch-events`](../../specs/test/cli/wf/watch-events.yaml).

### vift list hosts

**List the hosts under management**

```sh
aoex vift list hosts
```

Result: JSON; its fields include `hosts[].name`. Tested in [`hosts-and-platforms`](../../specs/test/cli/wf/hosts-and-platforms.yaml).

**The answer as JSON, for a script; a label k=v (env=prod, site=fra1); repeatable**

```sh
aoex vift list hosts --label env=prod --output json
```

Shows: `--label`, `--output json`. Result: JSON with `hosts.0.name` = `kvm1`. Tested in [`hosts-and-platforms`](../../specs/test/cli/wf/hosts-and-platforms.yaml).

### vift show host

**One host: its connections, the platforms and engines on it, its labels**

```sh
aoex vift show host --name kvm1
```

Result: JSON; its fields include `platforms[].name`, `connections.0`, `connections.1`. Tested in [`hosts-and-platforms`](../../specs/test/cli/wf/hosts-and-platforms.yaml).

**The answer as JSON, for a script**

```sh
aoex vift show host --name kvm1 --output json
```

Shows: `--output json`. Result: JSON with `platforms.0.name` = `kvm1-libvirt`, `platforms.1.name` = `kvm1-podman`. Tested in [`hosts-and-platforms`](../../specs/test/cli/wf/hosts-and-platforms.yaml).

### vift list placement-rules

**List the placement rules**

```sh
aoex vift list placement-rules
```

Result: One row per rule: apart, together, on or off, and its workloads. Tested in [`hosts-and-estates`](../../specs/test/cli/wf/hosts-and-estates.yaml).

**The answer as JSON, for a script**

```sh
aoex vift list placement-rules --output json
```

Shows: `--output json`. Checked against the command's parameters.

### vift list platforms

**List every platform and engine on every host, of both members**

```sh
aoex vift list platforms
```

Result: JSON; its fields include `platforms[].name`. Tested in [`hosts-and-platforms`](../../specs/test/cli/wf/hosts-and-platforms.yaml).

**The answer as JSON, for a script; on another host**

```sh
aoex vift list platforms --host host:kvm2 --output json
```

Shows: `--host`, `--output json`. Result: JSON with `platforms.0.name` = `kvm2-libvirt`. Tested in [`hosts-and-platforms`](../../specs/test/cli/wf/hosts-and-platforms.yaml).

### vift show platform

**One platform or engine**

```sh
aoex vift show platform --platform hyperv://nowhere
```

Result: JSON; its fields include `member`, `host`, `connected`. Tested in [`hosts-and-platforms`](../../specs/test/cli/wf/hosts-and-platforms.yaml).

**The answer as JSON, for a script**

```sh
aoex vift show platform --platform podman:///user --output json
```

Shows: `--output json`. Result: JSON with `member` = `vcft`, `host` = `host:kvm1`, `connected` = `false`. Tested in [`hosts-and-platforms`](../../specs/test/cli/wf/hosts-and-platforms.yaml).

### vift list pools

**List the resource pools the account sees, with what each holds of its limits**

```sh
aoex vift list pools
```

Result: One row per pool the account sees: its organisation, its shares, what it holds of each limit. Checked against the command's parameters.

**The answer as JSON, for a script**

```sh
aoex vift list pools --output json
```

Shows: `--output json`. Result: JSON with `pools.0.name` = `lab`. Tested in [`resource-pools`](../../specs/test/cli/wf/resource-pools.yaml).

### vift show pool

**One resource pool**

```sh
aoex vift show pool --name lab
```

Result: The limits, what is held and free, and one row per share. Tested in [`resource-pools`](../../specs/test/cli/wf/resource-pools.yaml).

**The answer as JSON, for a script**

```sh
aoex vift show pool --name lab --output json
```

Shows: `--output json`. Result: JSON with `limits.cpus` = `8`. Tested in [`resource-pools`](../../specs/test/cli/wf/resource-pools.yaml).

### vift search

**Find VMs and containers by name, label, image, port, address or node, in one list**

```sh
aoex vift search --text web
```

Result: One row per VM or container with its host and its address. Tested in [`built-commands`](../../specs/test/cli/wf/built-commands.yaml).

**The answer as JSON, for a script**

```sh
aoex vift search --text web --output json
```

Shows: `--output json`. Tested in [`built-commands`](../../specs/test/cli/wf/built-commands.yaml).

### vift info

**What vift is, and which of its commands are built**

```sh
aoex vift info
```

Result: One line per command and whether it is built. Checked against the command's parameters.

**The answer as JSON, for a script**

```sh
aoex vift info --output json
```

Shows: `--output json`. Tested in [`suite-skeleton`](../../specs/test/cli/wf/suite-skeleton.yaml).

### vift capacity

**CPU, memory and storage per host**

```sh
aoex vift capacity
```

Result: The estate inventory's view (`aoex estm list capacity`), one row per host. Tested in [`hosts-and-platforms`](../../specs/test/cli/wf/hosts-and-platforms.yaml).

**The answer as JSON, for a script; on another host**

```sh
aoex vift capacity --host host:pve9 --output json
```

Shows: `--host`, `--output json`. Result: JSON with `nodes.0.where` = `platform`. Tested in [`hosts-and-platforms`](../../specs/test/cli/wf/hosts-and-platforms.yaml).

### vift inventory

**Every VM and container of the estate, in one list, filtered by host, label, kind, state and owner**

```sh
aoex vift inventory
```

Result: JSON; its fields include `workloads[].name`, `workloads[].owner_shown`. Tested in [`hosts-and-platforms`](../../specs/test/cli/wf/hosts-and-platforms.yaml).

**The answer as JSON, for a script; only workloads of this kind**

```sh
aoex vift inventory --kind vm --state running --output json
```

Shows: `--kind`, `--state`, `--output json`. Result: JSON with `workloads.1.name` = `db1`. Tested in [`hosts-and-platforms`](../../specs/test/cli/wf/hosts-and-platforms.yaml).

**Only the customer's workloads; a label k=v (env=prod, site=fra1); repeatable**

```sh
aoex vift inventory --owner customer --label env=prod --output json
```

Shows: `--owner`, `--label`. Result: JSON with `workloads.0.name` = `web1`. Tested in [`hosts-and-platforms`](../../specs/test/cli/wf/hosts-and-platforms.yaml).

**On another host**

```sh
aoex vift inventory --host kvm2
```

Shows: `--host`. Result: JSON; its fields include `workloads[].name`, `workloads[].owner_shown`. Tested in [`hosts-and-platforms`](../../specs/test/cli/wf/hosts-and-platforms.yaml).

### vift members

**The members of the suite, the open and the closed source part of each, and whether each is installed here**

```sh
aoex vift members
```

Result: The text `2 member(s) of the suite, 1 installed here`. Tested in [`built-commands`](../../specs/test/cli/wf/built-commands.yaml).

**The answer as JSON, for a script**

```sh
aoex vift members --output json
```

Shows: `--output json`. Tested in [`built-commands`](../../specs/test/cli/wf/built-commands.yaml).

## Check

### vift check host

**Check that a host answers on each of its connections**

```sh
aoex vift check host --name demo
```

Result: JSON; its fields include `ok`, `checks[].ok`. Tested in [`drain-balance-undrain-live`](../../specs/test/cli/wf/drain-balance-undrain-live.yaml) (needs the real system).

**The answer as JSON, for a script**

```sh
aoex vift check host --name demo --output json
```

Shows: `--output json`. Result: JSON; its fields include `ok`, `checks[].ok`. Checked against the command's parameters.

### vift check placement

**Check that every placement rule holds where everything runs now**

```sh
aoex vift check placement
```

Result: The text `every one holds`. Tested in [`hosts-and-estates`](../../specs/test/cli/wf/hosts-and-estates.yaml).

**The answer as JSON, for a script**

```sh
aoex vift check placement --output json
```

Shows: `--output json`. Checked against the command's parameters.

### vift check pools

**Check the resource pools**

```sh
aoex vift check pools
```

Result: One line per finding: a pool above a limit, a share reserved and never confirmed, a share whose workload is not listed; exit 1 when one is found. Tested in [`resource-pools`](../../specs/test/cli/wf/resource-pools.yaml).

**The answer as JSON, for a script**

```sh
aoex vift check pools --output json
```

Shows: `--output json`. Checked against the command's parameters.

### vift check

**The self-test**

```sh
aoex vift check
```

Result: One line per check; exit 1 when one fails. Tested in [`built-commands`](../../specs/test/cli/wf/built-commands.yaml).

**The answer as JSON, for a script**

```sh
aoex vift check --output json
```

Shows: `--output json`. Tested in [`built-commands`](../../specs/test/cli/wf/built-commands.yaml).

## Run

### vift drain host

**Empty a host: its VMs, containers and pods move to other hosts, what cannot move is listed with the reason**

```sh
aoex vift drain host --name kvm1
```

Result: One line per workload: where it moved to, or why it cannot move; the host takes nothing new. Tested in [`hosts-and-estates`](../../specs/test/cli/wf/hosts-and-estates.yaml).

**See what would happen, and change nothing**

```sh
aoex vift drain host --name kvm1 --dry-run true
```

Shows: `--dry-run true`. Result: The text `web1 (vm) → host:kvm3` and `db1 (vm) → host:kvm2`. Tested in [`hosts-and-estates`](../../specs/test/cli/wf/hosts-and-estates.yaml).

**The answer as JSON, for a script**

```sh
aoex vift drain host --name kvm1 --output json
```

Shows: `--output json`. Tested in [`hosts-and-estates`](../../specs/test/cli/wf/hosts-and-estates.yaml).

**Set the to**

```sh
aoex vift drain host --name host:kvm1 --to host:kvm2
```

Shows: `--to`. Checked against the command's parameters.

**Copy what lies on the host's own disks with the move**

```sh
aoex vift drain host --name host:kvm1 --copy-storage true
```

Shows: `--copy-storage true`. Checked against the command's parameters.

### vift undrain host

**Take a drained host back**

```sh
aoex vift undrain host --name kvm2
```

Result: The text `takes workloads again`. Tested in [`hosts-and-estates`](../../specs/test/cli/wf/hosts-and-estates.yaml).

**The answer as JSON, for a script**

```sh
aoex vift undrain host --name demo --output json
```

Shows: `--output json`. Tested in [`drain-balance-undrain-live`](../../specs/test/cli/wf/drain-balance-undrain-live.yaml) (needs the real system).

**A call that ends with an error**

```sh
aoex vift undrain host --name kvm1
```

Shows: a call that fails. Result: The text `does not come back`. Tested in [`hosts-and-estates`](../../specs/test/cli/wf/hosts-and-estates.yaml).

### vift balance hosts

**Move workloads until the placement rules hold and no host is much more loaded than another**

```sh
aoex vift balance hosts
```

Result: The moves, those that mend a rule first, each with the load before and after. Checked against the command's parameters.

**See what would happen, and change nothing**

```sh
aoex vift balance hosts --threshold 100 --dry-run true --output json
```

Shows: `--threshold`, `--dry-run true`, `--output json`. Result: What it would do; nothing is changed. Tested in [`hosts-and-estates`](../../specs/test/cli/wf/hosts-and-estates.yaml).

**At most this many moves in one run**

```sh
aoex vift balance hosts --limit 3
```

Shows: `--limit`. Checked against the command's parameters.

**On another host**

```sh
aoex vift balance hosts --host host:kvm1 --host host:kvm2 --threshold 10
```

Shows: `--host`. Checked against the command's parameters.

### vift apply workloads

**Bring VMs and containers to the state a file describes**

```sh
aoex vift apply workloads --file /srv/demo/bad.yaml
```

Result: A change that fails ends the run (exit 1); what was done stays, and the next run goes on from there. Tested in [`apply-workloads`](../../specs/test/cli/wf/apply-workloads.yaml).

**See what would happen, and change nothing**

```sh
aoex vift apply workloads --file /srv/demo/state.yaml --dry-run true --output json
```

Shows: `--dry-run true`, `--output json`. Result: JSON with `dry_run` = `true`, `changed` = `0`. Tested in [`apply-workloads`](../../specs/test/cli/wf/apply-workloads.yaml).

## Make & delete

### vift create container

**Create a container on an engine**

```sh
aoex vift create container --container podman+node://node01/system/web
```

Result: What `aoex vcft create container` answers: the container, made and not started. Checked against the command's parameters.

**The answer as JSON, for a script**

```sh
aoex vift create container --container podman+node://node01/system/web --output json
```

Shows: `--output json`. Checked against the command's parameters.

**A call that ends with an error**

```sh
aoex vift create container --container podman:///user/web --dry-run true
```

Shows: a call that fails. Result: The text `--image`. Tested in [`create-handover`](../../specs/test/cli/wf/create-handover.yaml).

### vift delete estate

**Delete an estate**

```sh
aoex vift delete estate --name gone
```

Result: The estate is out of the search. Without the closed edition: E501 `not_in_edition`. Tested in [`hosts-and-estates`](../../specs/test/cli/wf/hosts-and-estates.yaml).

**See what would happen, and change nothing**

```sh
aoex vift delete estate --name demo --dry-run true
```

Shows: `--dry-run true`. Result: What it would do; nothing is changed. Checked against the command's parameters.

### vift define estate

**Name another estate and how its aoex is reached, for search and report across estates**

```sh
aoex vift define estate --name fra --via 'ssh ops@server01.example.com aoex'
```

Result: The estate is known to `search estates` and `report estates`. Without the closed edition: E501 `not_in_edition`. Tested in [`hosts-and-estates`](../../specs/test/cli/wf/hosts-and-estates.yaml).

**See what would happen, and change nothing**

```sh
aoex vift define estate --name demo --via 'ssh ops@server01.example.com aoex' --dry-run true
```

Shows: `--dry-run true`. Result: What it would do; nothing is changed. Checked against the command's parameters.

### vift create placement-rule

**Say which workloads stay apart or together, or which hosts they run on or keep off**

```sh
aoex vift create placement-rule --name web --rule apart
```

Result: The rule is in force for the next placement; nothing moves now. Tested in [`hosts-and-estates`](../../specs/test/cli/wf/hosts-and-estates.yaml).

**On another host**

```sh
aoex vift create placement-rule --name db --rule off --host host:kvm1 --host host:kvm3
```

Shows: `--host`. Result: The text `breaks the rule db`. Tested in [`hosts-and-estates`](../../specs/test/cli/wf/hosts-and-estates.yaml).

**Must (no move breaks it) · should (kept where another host does); empty = must**

```sh
aoex vift create placement-rule --name shop --rule together --strength should
```

Shows: `--strength`. Checked against the command's parameters.

**A call that ends with an error**

```sh
aoex vift create placement-rule --name db --rule on
```

Shows: a call that fails. Result: The text `needs --host`. Tested in [`hosts-and-estates`](../../specs/test/cli/wf/hosts-and-estates.yaml).

### vift delete placement-rule

**Delete a placement rule**

```sh
aoex vift delete placement-rule --name db
```

Result: The rule is gone; nothing moves. Tested in [`hosts-and-estates`](../../specs/test/cli/wf/hosts-and-estates.yaml).

**See what would happen, and change nothing**

```sh
aoex vift delete placement-rule --name demo --dry-run true
```

Shows: `--dry-run true`. Result: What it would do; nothing is changed. Checked against the command's parameters.

### vift create pool

**Make a resource pool**

```sh
aoex vift create pool --name theirs --organisation nokuma
```

Result: The pool with its organisation and its limits. Tested in [`resource-pools`](../../specs/test/cli/wf/resource-pools.yaml).

**The vCPUs its workloads may have together; the memory its workloads may have together, with its unit**

```sh
aoex vift create pool \
  --name lab \
  --organisation nokuma \
  --cpus 32 \
  --memory 128GiB \
  --storage 2TiB \
  --vms 20
```

Shows: `--cpus`, `--memory`, `--storage`, `--vms`. Checked against the command's parameters.

**The pool it lies in, of the same organisation**

```sh
aoex vift create pool --name lab-test --organisation nokuma --parent lab --cpus 8
```

Shows: `--parent`. Checked against the command's parameters.

### vift delete pool

**Delete a resource pool that holds no share and no other pool**

```sh
aoex vift delete pool --name lab
```

Result: The pool is gone; refused while it holds a share or another pool. Tested in [`resource-pools`](../../specs/test/cli/wf/resource-pools.yaml).

**The answer as JSON, for a script**

```sh
aoex vift delete pool --name demo --output json
```

Shows: `--output json`. Checked against the command's parameters.

### vift create vm

**Create a VM on a platform**

```sh
aoex vift create vm --platform libvirt+node://node01/system --name demo
```

Result: What `aoex vvft create vm` answers: the VM, defined and shut off. Checked against the command's parameters.

**The answer as JSON, for a script**

```sh
aoex vift create vm --platform libvirt+node://node01/system --name demo --output json
```

Shows: `--output json`. Checked against the command's parameters.

**A call that ends with an error**

```sh
aoex vift create vm
```

Shows: a call that fails. Result: The text `vift list platforms`. Tested in [`create-handover`](../../specs/test/cli/wf/create-handover.yaml).

## Add & remove

### vift add host

**Register a host under management**

```sh
aoex vift add host --name kvm1
```

Result: The host with its address and its connections. Tested in [`hosts-and-platforms`](../../specs/test/cli/wf/hosts-and-platforms.yaml).

**The answer as JSON, for a script; where the host is reached**

```sh
aoex vift add host \
  --name host:kvm1 \
  --address root@kvm1.example \
  --connection kvm1-podman \
  --label env=prod \
  --label site=fra1 \
  --output json
```

Shows: `--address`, `--connection`, `--label`, `--output json`. Result: JSON with `host` = `host:kvm1`, `labels.site` = `fra1`. Tested in [`hosts-and-platforms`](../../specs/test/cli/wf/hosts-and-platforms.yaml).

**The host's asset in asum**

```sh
aoex vift add host --name demo --asset PUMP-0042
```

Shows: `--asset`. Checked against the command's parameters.

### vift remove host

**Take a host out of management**

```sh
aoex vift remove host --name kvm1
```

Result: The host is off the list; its workloads stay where they run. Tested in [`hosts-and-platforms`](../../specs/test/cli/wf/hosts-and-platforms.yaml).

**Do it although something speaks against it; the answer as JSON, for a script**

```sh
aoex vift remove host --name kvm1 --force true --output json
```

Shows: `--force true`, `--output json`. Tested in [`hosts-and-platforms`](../../specs/test/cli/wf/hosts-and-platforms.yaml).

### vift onboard host

**Take a host under management in one run**

```sh
aoex vift onboard host --name demo
```

Result: JSON; its fields include `ok`, `steps[].outcome`, `steps[].detail`. Checked against the command's parameters.

**Where the host is reached; some of the steps, with commas**

```sh
aoex vift onboard host --name kvm0 --address 192.0.2.10 --steps register,check
```

Shows: `--address`, `--steps`. Result: JSON; its fields include `ok`, `steps[].outcome`, `steps[].detail`. Tested in [`onboard-host`](../../specs/test/cli/wf/onboard-host.yaml).

**The answer as JSON, for a script; a label k=v (env=prod, site=fra1); repeatable**

```sh
aoex vift onboard host \
  --name kvm1 \
  --address root@kvm1.example \
  --label env=test \
  --platform libvirt+ssh://kvm1/system \
  --engine podman://kvm1 \
  --steps register,discover,ingest,probe,monitor \
  --output json
```

Shows: `--label`, `--platform`, `--engine`, `--output json`. Result: JSON with `ok` = `true`, `steps.0.detail` = `host:kvm1`, `steps.3.outcome` = `ok`. Tested in [`onboard-host`](../../specs/test/cli/wf/onboard-host.yaml).

**See what would happen, and change nothing**

```sh
aoex vift onboard host \
  --name kvm1 \
  --address root@kvm1.example \
  --label env=test \
  --platform libvirt+ssh://kvm1/system \
  --engine podman://kvm1 \
  --dry-run true \
  --output json
```

Shows: `--dry-run true`. Result: JSON with `dry_run` = `true`, `steps.0.step` = `register`, `steps.0.outcome` = `would`. Tested in [`onboard-host`](../../specs/test/cli/wf/onboard-host.yaml).

## Change

### vift update host

**Change a host's address, connections or labels**

```sh
aoex vift update host --name demo
```

Result: JSON; its fields include `connections.0`, `asset_seen.class`. Checked against the command's parameters.

**The answer as JSON, for a script; where the host is reached**

```sh
aoex vift update host \
  --name kvm1 \
  --address kvm1.example:2222 \
  --label site= \
  --label rack=r7 \
  --output json
```

Shows: `--address`, `--label`, `--output json`. Result: JSON with `address` = `kvm1.example:2222`, `labels.rack` = `r7`, `connections.0` = `kvm1-podman`. Tested in [`hosts-and-platforms`](../../specs/test/cli/wf/hosts-and-platforms.yaml).

**The host's asset in asum**

```sh
aoex vift update host --name kvm1 --asset none --output json
```

Shows: `--asset`. Result: JSON with `asset` = `null`. Tested in [`hosts-and-platforms`](../../specs/test/cli/wf/hosts-and-platforms.yaml).

**A connection of the host**

```sh
aoex vift update host \
  --name kvm1 \
  --address 192.0.2.10:1 \
  --connection kvm1-libvirt \
  --connection kvm1-podman
```

Shows: `--connection`. Result: JSON; its fields include `connections.0`, `asset_seen.class`. Tested in [`hosts-and-platforms`](../../specs/test/cli/wf/hosts-and-platforms.yaml).

### vift update pool

**Change a resource pool's limits**

```sh
aoex vift update pool --name lab --cpus 99
```

Shows: `--name`, `--cpus`. Result: The pool with its new limits; refused below what it holds. Tested in [`resource-pools`](../../specs/test/cli/wf/resource-pools.yaml).

**The memory its workloads may have together, with its unit**

```sh
aoex vift update pool --name lab --cpus 5 --memory none
```

Shows: `--memory`. Tested in [`resource-pools`](../../specs/test/cli/wf/resource-pools.yaml).

**The answer as JSON, for a script**

```sh
aoex vift update pool --name demo --output json
```

Shows: `--output json`. Checked against the command's parameters.

### vift reserve share

**Take a workload's share of a pool before it is made**

```sh
aoex vift reserve share --pool lab --workload libvirt://kvm1/system/x --cpus 1
```

Shows: `--pool`, `--cpus`. Result: The share is reserved; above a limit it is refused by name and nothing is held. Tested in [`resource-pools`](../../specs/test/cli/wf/resource-pools.yaml).

**The answer as JSON, for a script; the memory it takes, with its unit**

```sh
aoex vift reserve share \
  --pool lab \
  --workload libvirt://kvm1/system/db \
  --cpus 4 \
  --memory 12GiB \
  --output json
```

Shows: `--memory`, `--output json`. Result: JSON with `state` = `reserved`. Tested in [`resource-pools`](../../specs/test/cli/wf/resource-pools.yaml).

**Kind: vm · container**

```sh
aoex vift reserve share --pool batch --workload podman://kvm1/user/job --kind container --cpus 2
```

Shows: `--kind`. Result: JSON; its fields include `state`. Tested in [`resource-pools`](../../specs/test/cli/wf/resource-pools.yaml).

## Decide

### vift confirm share

**Say that a workload with a reserved share is there**

```sh
aoex vift confirm share --workload libvirt://kvm1/system/db
```

Result: The share is held: the workload is there. Tested in [`resource-pools`](../../specs/test/cli/wf/resource-pools.yaml).

**The answer as JSON, for a script**

```sh
aoex vift confirm share --workload libvirt://kvm1/system/db --output json
```

Shows: `--output json`. Checked against the command's parameters.

## Keep & clean

### vift retire host

**Retire a drained host**

```sh
aoex vift retire host --name kvm1
```

Result: The text `host:kvm1 retired`. Tested in [`hosts-and-estates`](../../specs/test/cli/wf/hosts-and-estates.yaml).

**See what would happen, and change nothing**

```sh
aoex vift retire host --name demo --dry-run true
```

Shows: `--dry-run true`. Result: What it would do; nothing is changed. Checked against the command's parameters.

### vift release share

**Give a workload's share back to its pool**

```sh
aoex vift release share --workload podman://kvm1/user/job
```

Result: The share is back in its pool. Tested in [`resource-pools`](../../specs/test/cli/wf/resource-pools.yaml).

**The answer as JSON, for a script**

```sh
aoex vift release share --workload libvirt://kvm1/system/db --output json
```

Shows: `--output json`. Result: JSON with `released` = `false`. Tested in [`resource-pools`](../../specs/test/cli/wf/resource-pools.yaml).

## Settings & reference

### vift config

**The settings of vift and the value each has here**

```sh
aoex vift config
```

Result: One row per setting with its value and where it comes from. Tested in [`built-commands`](../../specs/test/cli/wf/built-commands.yaml).

**The answer as JSON, for a script**

```sh
aoex vift config --output json
```

Shows: `--output json`. Tested in [`built-commands`](../../specs/test/cli/wf/built-commands.yaml).

### vift docs

**The documents of vift, or one of them**

```sh
aoex vift docs
```

Result: The list of the documents; with a name the document itself. Tested in [`built-commands`](../../specs/test/cli/wf/built-commands.yaml).

**The answer as JSON, for a script**

```sh
aoex vift docs --output json
```

Shows: `--output json`. Tested in [`built-commands`](../../specs/test/cli/wf/built-commands.yaml).

**The one with this name**

```sh
aoex vift docs --name architecture
```

Shows: `--name`. Tested in [`built-commands`](../../specs/test/cli/wf/built-commands.yaml).

## Without an example

- `delete policy`, `get policy`, `set policy`: the same in every family
