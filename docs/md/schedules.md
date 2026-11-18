---
kind: reference
topic: schedules
---

# VIFT schedules

*When AO fault-tolerant virtualisation's commands run. VIFT ships no schedule; every command runs when it is called, or when a stored command with a schedule calls it (wfen).*

## Schedules this family is made for (target)

- The capacity read-out per host, daily, into a report (`capacity --output json` as a stored command).
- They are wfen's command templates with schedules — the one command with its parameters, and when it runs; no family-own scheduler.
