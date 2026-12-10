# VIFT examples

What ships under `specs/example`: one runnable workflow per example (`wf/`). This page is what the GUI's examples documents window shows for the vift family.

vift is the suite over vvft (fault-tolerant VMs) and vcft (fault-tolerant containers); the members' own examples show VMs and containers per platform.

Run one with `scripts/aoex.sh vift example <name>`, all of them with `scripts/aoex.sh vift test example`.

## execute

| Example | Card | What it shows |
|---|---|---|
| `suite-members-and-self-test` | `members` | The suite's members (vvft, vcft) and their editions, which commands are built, the settings, the self-test, the documents — and the members' own info. |

## govern

| Example | Card | What it shows |
|---|---|---|
| `set-policy-members` | `set policy` | Store a parameter policy for `vift members` (JSON output), read it back and run members with it. |

## Notes

- The host, platform and inventory commands have no example card here; scenario `hosts-and-platforms` shows them against a stand-in of the inventory.
- `events` is phase P1 — it answers "not built yet" and gets its example when built.
