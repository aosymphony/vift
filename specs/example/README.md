# VIFT examples

What ships under `specs/example`: one runnable workflow per example (`wf/`). This page is what the GUI's examples documents window shows for the vift family.

vift is the suite over vvft (fault-tolerant VMs) and vcft (fault-tolerant containers); the members' own examples show VMs and containers per platform.

Run one with `scripts/aoex.sh vift example <name>`, all of them with `scripts/aoex.sh vift test example`.

## execute

| Example | Card | What it shows |
|---|---|---|
| `host-under-management` | `add host` | Register a host (address, labels, its asum asset where `ASSET` names one), list and show it with the platforms on it and what asum says of its asset, check that it answers, and take it out of management again. |
| `onboard-a-host` | `onboard host` | Take a host under management in one run: the dry run of the six steps (register, check, discover, ingest, probe, monitor) with the command behind each, then register and check — or every step, with `STEPS` empty — show the host, and take it out of management again. |
| `events-of-both-members` | `events` | The events of vvft and vcft in one stream, the newest first; one host's events; a follow of the new ones for a few seconds. |
| `suite-members-and-self-test` | `members` | The suite's members (vvft, vcft), the open and the closed source part of each, which commands are built, the settings, the self-test, the documents — and the members' own info. |

## govern

| Example | Card | What it shows |
|---|---|---|
| `set-policy-members` | `set policy` | Store a parameter policy for `vift members` (JSON output), read it back and run members with it. |

## Notes

- `host-under-management` changes nothing on the host: it registers it, reads it and takes it out of the register again; scenario `hosts-and-platforms` shows the same commands with their refusals against a stand-in of the inventory and of asum.
- The platform and inventory commands have no example card of their own; `show-host` shows the platforms on the host.
