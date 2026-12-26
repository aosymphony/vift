---
kind: positioning
translated_from: {source: md/why-we-win.md, sha256: 746bacdc6bfb1842cde8108877c614a79baeecc5b28de35108812052d7df5400, lang: de}
---

# VIFT — Warum wir gewinnen

*Die Suite für VM- und Containerverwaltung: die verwalteten Hosts, der gemeinsame Bestand an VMs und Containern und ihre Mitglieder vvft und vcft. Die Positionierung; die Gap-Analyse sagt für jede Aussage, was gebaut ist und was nicht.*

*Begleitdokument zu [gap-analysis.md](./gap-analysis.md).*

- *Zielgruppen: Vertrieb, Sales Engineering, Partner, Produktmanagement.*

## Die Aussagen

- VMs und Container jeder Plattform in einer Bestandssicht, je Host, mit Kapazität und Live-Zustand.
- Verwaltete Hosts als Objekte, die beide Mitglieder teilen: ein Host, einmal registriert.
- Die Suite setzt die anderen Produkte von AO zusammen — Datensicherung, Discovery, Monitoring, Benachrichtigungen —, statt sie neu zu bauen.

## Wo es steht

- Jedes vift-Kommando ist gebaut: die verwalteten Hosts, die Plattformen, das gemeinsame Inventar, die Suche, die Kapazität und die zusammengeführten Ereignisse beider Mitglieder ([`commands.md`](commands.md)).
- Der Closed-Source-Build leert Hosts, nimmt sie außer Betrieb und balanciert sie über vvft und vcft, mit Platzierungsregeln und Empfehlungen, und sucht und berichtet über Bestände hinweg ([`hosts-and-estates.md`](hosts-and-estates.md)).
- vift erreicht selbst keine Plattform: Die Plattformen werden von seinen Mitgliedern vvft und vcft verwaltet.
