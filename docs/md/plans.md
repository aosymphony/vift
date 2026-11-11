---
kind: reference
topic: plans
---

# VMCS plans

*What AO VM and container management will run, and when — as the workflow engine plans it. VMCS ships no plan of its own; its scheduled commands stand in the engine's plan with every other family's ([`ao-wfen/docs/md/plans.md`](../../../ao-wfen/docs/md/plans.md)).*

## The plan

- `aoex wfen plan`, what a planned run shows and the Plans windows: [the plan](../../../ao-ao/docs/md/plans.md#the-plan).

## Projects

- Bringing a site under management is a project: its automated steps are `host-onboard` per host, its manual steps (access, credentials) are `work:` steps planned in ao-proj.
- In phase P0 no command of the family changes anything; a plan can name them, and they answer "not built yet".
