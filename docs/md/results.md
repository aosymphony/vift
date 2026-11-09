---
kind: reference
topic: results
---

# VMCS results

*What a run of AO VM and container management leaves behind for a person, in the three classes of results: outputs, statuses and events. VMCS declares no results of its own (no `specs/run/results.yaml`).*

## Outputs

| Command | Result | Where |
|---|---|---|
| `members` | The members of the suite, their editions, and whether each is installed here | stdout (`--output text\|json`) |
| `info` | What vmcs is, and which of its commands are built | stdout (`--output text\|json`) |
| `docs` | The documents of vmcs, or one of them | stdout (`--output text\|json`) |
| `config` | The settings of vmcs and the value each has here | stdout (`--output text\|json`) |
| `check` | The self-test: the message catalogue, the settings and the command table agree | stdout (`--output text\|json`) |
| `policy set` | the stored policy, its next version | the policy store |

## Statuses

- `check`: ok, or every finding (exit 1).
- A command not built yet: exit 2 and `VMCS1001E`.

## Events

- Every run's messages (Results → Messages), each with its id (`VMCS<NNNN><S|I|W|E>`, catalogue `specs/msgs/messages.yaml`).
- The events of the platforms (VM or container stopped unexpectedly, a host unreachable, a snapshot past its retention, a pool over its threshold, a scan above the policy's severity, a console session on env=prod, an operation waiting for an approval) come with the providers (target).
