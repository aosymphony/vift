---
kind: reference
topic: plans
---

# VIFT plans

*What AO fault-tolerant virtualisation will run, and when — as the workflow engine plans it. VIFT ships no plan of its own; its scheduled commands stand in the engine's plan with every other family's ([`wfen/docs/md/plans.md`](../../../wfen/docs/md/plans.md)).*

## The plan

- `aoex wfen plan`, what a planned run shows and the Plans windows: [the plan](../../../ao/docs/md/plans.md#the-plan).

## Projects

- Bringing a site under management is a project: its automated steps are `add host` and `check host` per host and the registration of its platforms and engines, its manual steps (access, credentials) are `work:` steps planned in proj.
- A plan can name any vift command; every one is built.
