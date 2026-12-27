---
kind: reference
topic: plans
translated_from: {source: md/plans.md, sha256: 256ed411965dd62e54050d93026b31fd5532bd521649e8e7c10b00693ad7d528, lang: de}
---

# VIFT-Pläne

*Was AO fault-tolerant virtualisation ausführen wird und wann — so, wie die Workflow-Engine es plant. VIFT liefert keinen eigenen Plan; seine geplanten Kommandos stehen im Plan der Engine neben denen jeder anderen Familie ([`wfen/docs/md/plans.md`](../../../wfen/docs/md/plans.md)).*

## Der Plan

- `aoex wfen plan`, was ein geplanter Lauf zeigt, und die Plans-Fenster: [der Plan](../../../ao/docs/md/plans.md#the-plan).

## Projekte

- Einen Standort in die Verwaltung zu bringen ist ein Projekt: Seine automatisierten Schritte sind `add host` und `check host` je Host und die Registrierung seiner Plattformen und Engines, seine manuellen Schritte (Zugang, Zugangsdaten) sind `work:`-Schritte, geplant in proj.
- Ein Plan kann jedes vift-Kommando nennen; jedes ist gebaut.
