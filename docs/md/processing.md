---
kind: architecture
---

# VIFT processing

## How each vift command is processed, step by step, marked built or target

*Consumers: engineers, product management, reviewers*

## A call today (built)

1. `aoex vift serve …` starts the REST API (clap `command_spec::rest`) and nothing else.
2. A call whose words name a command of a later phase (and asks for no help) is answered at once: message `VIFT1001E` with the phase, exit 2; nothing is parsed further, nothing runs, no workload is handed to wlen.
3. Every other call goes through the shared parser of clap: the policies (`set | get policy`, `--policy`), the empty values, the access gate, the dry run, the hand-over to wlen of a command that changes state.
4. The command runs; every vift command is built. A command of the closed part answers `E501 not_in_edition` in the open source edition.
5. A command answers one catalogued message (`VIFT<NNNN>`, stderr and the family's message file) and its result on stdout (`--output text|json`).

## A management call (in the member vift hands it to)

1. The target URI is resolved: its scheme names the provider, its host the connection.
2. The caller's rights are checked for the operation and its scope; a destructive operation on env=prod waits for an approval.
3. The parameter policy of the command fills what the call does not set (sizes, image trust).
4. The provider's client calls the platform or engine (its API first, its CLI as the fallback; secrets by environment or file, never on the command line).
5. The outcome is a catalogued message, a JSON result, an event (msgh, delivered by ntfr routes) and, for a create or delete of an asset, an asim ingest.
6. Live state comes from the platforms' event streams where they have one, from polling where they have none.

## The compound commands (target, no card yet)

| Card | Steps | Phase |
|---|---|---|
| `host-onboard` | vift add host → vift check host → disc sweep of the host → asim ingest → vvft/vcft platform probe → moni check bind | P4 |
| `host-retire` | `drain host` → vift remove host → asum retire | P4 |
