---
kind: overview
translated_from: {source: md/master.md, sha256: cc3cf23a535960e588e9435eb67aed11c0301cddff9f9a64d9d1482ae389806c, lang: de}
---

# VIFT-Master

## AO fehlertolerante Virtualisierung — Die Suite für die Verwaltung von VMs und Containern: die verwalteten Hosts, der gemeinsame Bestand an VMs und Containern und ihre Mitglieder vvft und vcft.

*Zielgruppe: Produktmanagement, Sales Engineering, Operatoren, Ingenieure, die neu bei vift sind*

## Was es ist

- VIFT verwaltet die virtuellen Maschinen und Container des Kunden über die Plattformen hinweg, auf denen sie laufen, aus einer CLI, einer REST-API und einer GUI, mit den Rechten, Richtlinien, Workflows, Benachrichtigungen und dem Audit von AO.
- Die Suite hält keine eigenen Workloads: Ihre Mitglieder halten sie.
- vvft verwaltet virtuelle Maschinen auf Hypervisoren und VM-Plattformen.
- vcft verwaltet OCI-Container und Pods, Systemcontainer, Sandbox- und HPC-Container, Wasm-Module und die Images und Registries, aus denen sie kommen.
- Die Suite hält, was beide Mitglieder teilen: die verwalteten Hosts, das Objektvokabular und die Endpunkt-URIs, die gemeinsame Bestandsansicht und die mitgliederübergreifenden Kommandos; die Plattform-Clients gehören den Mitgliedern.
- Die Suite installiert beide Mitglieder (`DEP_FAMILIES="vvft vcft"`).
- Virtualisierung ist in jeder Produkt- und Suite-Installation enthalten: AO nutzt sie selbst, für seine Labs und seine Provider.

| Einordnung | Suite (VM und Container) · Mitglieder vvft (VM), vcft (Container) |
|---|---|
| Kommando | `aoex vift` (Binary `aoex-vift`) |
| Meldungen | `VIFT<NNNN><severity>` (`specs/msgs/messages.yaml`) |
| REST-API | `aoex vift serve` — `/api/v1/vift` |
| GUI | die Fenster der Familie in der Gruppe Estate operations |
| Mitglieder | vvft (VM-Verwaltung, Disziplin vm), vcft (Containerverwaltung, Disziplin container) |

## Wo es steht

- Jedes vift-Kommando ist gebaut: das Kommando, seine Kataloge, seine REST-API und seine GUI; das Host-Register ist sein eigenes; `list platforms`, `inventory`, `search` und `capacity` lesen das Inventar des Bestands; `events` führt die Ereignisdatensätze der Mitglieder zusammen; die Closed-Source-Kommandos für Leeren, Außerbetriebnahme, Ausgleich und Platzierung handeln über vvft und vcft; vift erreicht selbst keine Plattform.
- Ein nicht gebautes Kommando würde `VIFT1001E` „not built yet (phase Pn …)“ antworten und mit 2 enden; es gibt nie vor, etwas getan zu haben.
- `aoex vift info` listet jedes Kommando und ob es gebaut ist.

| Zustand | Was | Kommandos |
|---|---|---|
| gebaut | jedes Kommando der Tabelle ([`commands.md`](commands.md)) | 33 |

## Open Source und Closed Source

- Open Source: Hosts, Inventar, die gemeinsame Bestandsansicht, Ereignisse, die Kapazitätsauskunft, `create vm` und `create container`, an die Mitglieder übergeben.
- Closed Source (`vift.enterprise`): Leeren und Außerbetriebnahme von Hosts über die Mitglieder hinweg, Platzierungsregeln, Lastausgleich, Suche und Berichte über einen Bestand hinaus, Platzierungsempfehlungen.

## Die Dokumente

- [`architecture.md`](architecture.md) — der Platz in der Suite, die Crates, die Objekte, die Grenzen.
- [`processing.md`](processing.md) — wie ein Kommando verarbeitet wird, Schritt für Schritt.
- [`assets.md`](assets.md) — was verwaltet wird und was gelesen und geschrieben wird.
- [`commands.md`](commands.md) — jedes Kommando mit seiner Phase.
- [`configs.md`](configs.md) — die Einstellungen und die Dateien.
- [`policies.md`](policies.md) — die Parameterrichtlinien — Größen, Vertrauen in Images.
- [`providers.md`](providers.md) — was vift erreicht, und welches Mitglied den Client jeder Plattform hält.
- [`plans.md`](plans.md) — die Pläne und Projekte, in denen die Kommandos stehen.
- [`schedules.md`](schedules.md) — wann die Kommandos laufen.
- [`results.md`](results.md) — was ein Lauf hinterlässt.
- [`scripts.md`](scripts.md) — der Shell-Einstiegspunkt.
- [`gap-analysis.md`](gap-analysis.md) — der Vergleich mit den Wettbewerbern.
- [`why-we-win.md`](why-we-win.md) — die Positionierung.

## Diagramme

- Das Bild ist eine Ansicht des erzeugten LikeC4-Modells (`aoex diag`), nie eine Zeichnung; die Architekturseite trägt die anderen Ansichten der Familie.

![vift: Kontext — die Familien, die es braucht und ausführt, seine Engines und seine unterstützenden Produkte](../diagrams/likec4/fam_vift.svg)
