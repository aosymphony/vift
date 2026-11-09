---
kind: reference
topic: policies
---

# VMCS policies

*A policy of AO VM and container management is a PARAMETER policy: a named set of one command's parameters with their values, stored and versioned — the fleet policy model (ao-clap `policy-lib`).*

## The default policy of every command

- Every command has its default policy, named like the command: its parameters that have a default, with their defaults.
- `aoex vmcs policy get --command <command>` shows a command's policies; `aoex vmcs policy set --command <command> --name <name> --<param> <value> …` stores one.
- `aoex vmcs <command> --policy <name>` runs with it; a parameter given on the call overrides the policy's value (warned, `VMCS8003W`).

## Policies this family uses for (target)

- The suite's listings (`inventory`, `capacity`, `search`) take their filters from a policy: a saved view is a policy of `inventory`.
- The members' sizes and image trust are theirs (vmmg, csmg).
- Templates are objects, not policies.
- Schedules are wfen's: a stored command with a schedule (a power schedule, a snapshot cleanup, an image hygiene run).
