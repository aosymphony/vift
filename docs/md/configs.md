---
kind: reference
topic: configs
---

# VMCS configuration

## The settings, the files and the environment of vmcs

*Consumers: operators, deployment engineers*

- The settings catalogue is `specs/configs/settings.yaml` (the fleet's format, ao-cfgs); `aoex vmcs config` shows each setting and the value it has here; `aoex cfgs set <key> <value>` changes one.

| Setting | Environment | File | Default | What |
|---|---|---|---|---|
| `vmcs.runs.wl-launch` | `AO_VMCS_WL_LAUNCH` | `$AO_HOME/config/vmcs/runs.env` | default | how a run of vmcs reaches the workload engine wlen (daemon · spawn) |
| `vmcs.runs.wl-fast` | `AO_VMCS_WL_FAST` | `$AO_HOME/config/vmcs/runs.env` | default | whether a step of vmcs runs as a fast wlen run |

## The places

- `$AO_HOME/vmcs/` — the installed family: `bin/aoex-vmcs`, man pages, specs, docs.
- `$AO_HOME/config/vmcs/` — its configuration files.
- `$AO_DATA/` — its messages and the REST server's run records (`$AO_DATA/state/vmcs/rest/runs/`).

## The ports

- The GUI port of vmcs is the next free one of the estate's port map (`fgui-ports.map`), appended at the install.
- The REST port of `aoex vmcs serve` is the GUI port + 100.
- vmcs listens on nothing else, so it declares no `specs/deploy/host/ports.yaml`.

## Connections (target)

- A platform or engine is reached through a provider connection (ao-prvd connection types) with its secrets by reference (`_file`, `_env`, `_ref`) — never inline, never on a command line.
