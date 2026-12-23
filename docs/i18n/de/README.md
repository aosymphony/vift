---
translated_from: {source: ../README.md, sha256: ee871a0863c00ebdd581433c08a7df5e18081d3527e4c932ce33cdba5a472b8d, lang: de}
---

# vift — FT-Virtualisierung, die Suite

**Die virtuellen Maschinen und Container des Kunden, über die Plattformen hinweg, auf denen sie laufen, aus einem Kommando, einer REST-API und einer GUI — und die Mitglieder, die sie halten.** FT heißt fehlertolerant: Eine VM oder ein Container läuft ohne Unterbrechung weiter, wenn ihr Host ausfällt. VIFT ist eine Suite: Die VMs gehören vvft, die Container vcft; die Suite hält, was beide teilen.

- Virtualisierung ist in jeder Produkt- und Suite-Installation enthalten: AO nutzt sie selbst, für seine Labs und seine Provider.

> **Suite (VM und Container)** · Mitglieder **vvft** (VM), **vcft** (Container) · Oberflächen: **CLI** (`aoex vift`) · **REST** (`aoex vift serve`, `/api/v1/vift`) · **GUI** (Gruppe Estate operations)

| Mitglied | was es hält | das Kommando |
|---|---|---|
| [vvft](../vvft/README.md) — FT VM-Virtualisierung | virtuelle Maschinen auf KVM/libvirt, VMware vSphere, Hyper-V, Proxmox VE und den anderen VM-Plattformen | `aoex vvft` |
| [vcft](../vcft/README.md) — FT Container-Virtualisierung | OCI-Container und Pods, Systemcontainer, Sandbox- und HPC-Container, Wasm-Module, Images, Registries | `aoex vcft` |

## Was die Suite hält

- die verwalteten Hosts (`host:<name>`): ihre Verbindungen, ihre Labels, die Plattformen und Engines darauf
- das Objektvokabular und die Endpunkt-URIs, die beide Mitglieder nutzen
- die Clients der Plattformen, die beide Mitglieder bedienen: Incus, Proxmox VE, die OCI-Distribution-API
- die gemeinsame Bestandsansicht: jede VM und jeder Container, je Host, mit Kapazität und Live-Zustand
- die mitgliederübergreifenden Kommandos: Aufnahme, Leeren und Außerbetriebnahme von Hosts

## Wo es steht

- Das Kommando, seine Kataloge, seine REST-API und seine GUI-Fenster; die verwalteten Hosts, die Plattformen und das gemeinsame Inventar über dem Inventar des Bestands; es erreicht selbst keine Plattform.
- Alle 33 Kommandos sind gebaut; `events` zeigt die Ereignisdatensätze beider Mitglieder in einem Strom.
- `aoex vift info` listet jedes Kommando und ob es gebaut ist; [`docs/md/commands.md`](docs/md/commands.md) ist dieselbe Tabelle.

## Das Kommando

```
aoex vift add|show|update|remove|check host · list hosts
aoex vift list platforms · show platform
aoex vift inventory
aoex vift capacity
aoex vift events
aoex vift search
aoex vift members
aoex vift info
aoex vift docs
aoex vift config
aoex vift check
aoex vift set|get policy
aoex vift serve
```

## Open Source und Closed Source

- Open Source: Hosts, Inventar, die gemeinsame Bestandsansicht, Ereignisse, die Kapazitätsauskunft, die gemeinsamen Clients (Incus, Proxmox, OCI Distribution).
- Closed Source (`vift.enterprise`): Leeren und Außerbetriebnahme von Hosts über die Mitglieder hinweg, Platzierungsregeln, Lastausgleich, Suche und Berichte über einen Bestand hinaus, Platzierungsempfehlungen.
- Die Lizenzen: [`LICENSE`](LICENSE).

## Bauen und Testen

```sh
cargo build
cargo test
scripts/aoex.sh vift generate specs-cli     # specs/run/cli/cli.yaml from the command table
scripts/aoex.sh vift generate man           # cli/man
```

- Die Kommandotabelle ist `lib/core/src/surface.rs`; nach einer Änderung die Spec, die Man-Pages und die atomaren Karten neu erzeugen (`ao/scripts/build/gen-atomic-cards.py`, `gen-wf-scripts.py`).
- Die lokale gemeinsame Entwicklung baut über ein von Git ignoriertes `[patch]` in `.cargo/config.toml` gegen die Geschwister-Checkouts.

## Dokumente

- [`docs/md/master.md`](docs/md/master.md)
- [`docs/md/architecture.md`](docs/md/architecture.md)
- [`docs/md/processing.md`](docs/md/processing.md)
- [`docs/md/assets.md`](docs/md/assets.md)
- [`docs/md/commands.md`](docs/md/commands.md)
- [`docs/md/configs.md`](docs/md/configs.md)
- [`docs/md/policies.md`](docs/md/policies.md)
- [`docs/md/providers.md`](docs/md/providers.md)
- [`docs/md/plans.md`](docs/md/plans.md)
- [`docs/md/schedules.md`](docs/md/schedules.md)
- [`docs/md/results.md`](docs/md/results.md)
- [`docs/md/scripts.md`](docs/md/scripts.md)
- [`docs/md/gap-analysis.md`](docs/md/gap-analysis.md)
- [`docs/md/why-we-win.md`](docs/md/why-we-win.md)

- Die Mitglieder, ihre Kommandos nach Aufgabe und wie sie zusammenarbeiten: [docs/md/suite.md](docs/md/suite.md).
