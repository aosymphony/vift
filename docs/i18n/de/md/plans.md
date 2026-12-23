---
kind: reference
topic: plans
translated_from: {source: md/plans.md, sha256: 8ff026fe0ff931d7da210746dace2e91c7b069c5c0e84226d2f9c3a87af647ca, lang: de}
---

# VIFT-Pläne

*Was AO fault-tolerant virtualisation ausführen wird und wann — so, wie die Workflow-Engine es plant. VIFT liefert keinen eigenen Plan; seine geplanten Kommandos stehen im Plan der Engine neben denen jeder anderen Familie ([`wfen/docs/md/plans.md`](../../../wfen/docs/md/plans.md)).*

## Der Plan

- `aoex wfen plan`, was ein geplanter Lauf zeigt, und die Plans-Fenster: [der Plan](../../../ao/docs/md/plans.md#the-plan).

## Projekte

- Einen Standort in die Verwaltung zu bringen ist ein Projekt: Seine automatisierten Schritte sind `host-onboard` je Host, seine manuellen Schritte (Zugang, Zugangsdaten) sind `work:`-Schritte, geplant in proj.
- Ein Plan kann jedes vift-Kommando nennen; jedes ist gebaut.
