---
kind: reference
topic: policies
---

# VMCS policies

*A policy of AO VM and container management is a PARAMETER policy: a named set of one command's parameters with their values, stored and versioned — the fleet policy model (ao-clap `policy-lib`).*

## The default policy of every command

- The model, precedence, entry policies, `policy set` and `policy get`, the store and the messages 8000–8099: [parameter policies in every family](../../../ao-ao/docs/md/policies.md#parameter-policies-in-every-family).

## Policies this family uses for (target)

- The suite's listings (`inventory`, `capacity`, `search`) take their filters from a policy: a saved view is a policy of `inventory`.
- The members' sizes and image trust are theirs (vmmg, csmg).
- Templates are objects, not policies.
- Schedules are wfen's: a stored command with a schedule (a power schedule, a snapshot cleanup, an image hygiene run).
