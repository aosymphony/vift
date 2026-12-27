---
kind: architecture
translated_from: {source: md/architecture.md, sha256: aa7ac43a241938c5d01a170946a9c45f2ef51e042778f007fde96b05b9d1590f, lang: de}
---

# vift-Architektur

## AO fehlertolerante Virtualisierung — der Platz in der Suite, die Crates, die Objekte, die Grenzen

*Zielgruppe: Ingenieure, Architekten, technische Prüfer*

## Der Platz in der Suite

- Die Suite vift hält, was ihre Mitglieder teilen: die verwalteten Hosts, das Modell und die Endpunkt-URIs, die gemeinsame Bestandsansicht, die mitgliederübergreifenden Kommandos.
- vvft hält die Clients der VM-Plattformen, VM-Vorlagen, VM-Plattenabbilder, VM-Snapshots und eigenständige MicroVMs.
- vcft hält die Clients der Engines für OCI, Systemcontainer, HPC und Wasm, die Laufzeitklassen, Images, Registries, Signieren, Scannen und Stacks.
- Die Suite ruft ihre Mitglieder über deren Kommandos auf (`aoex vvft`, `aoex vcft`) und installiert sie (`DEP_FAMILIES`); kein Mitglied baut mit einem Crate der Suite.
- Eine Plattform, die beide Mitglieder bedient, hat ihren Client in einem Mitglied: Der Proxmox-VE-Client von vcft baut auf Transport und Anmeldung von vvft auf (`vvft-remote`); für Incus hat jedes Mitglied seinen eigenen Client; der Client für die OCI Distribution gehört vcft.

## Die Crates

| Crate | Pfad | Was |
|---|---|---|
| `vift-lib-core` | `lib/core` | die Kommandotabelle (`surface.rs`: jedes Kommando, seine Hilfe, Flags und Phase) und die Kommandos, die jede VIFT-Familie teilt — `info`, `docs`, `config`, `check` und die katalogisierte Antwort eines noch nicht gebauten Kommandos |
| `aoex-vift` | `cli` | das Kommando: Sein clap-Baum wird aus der Tabelle gebaut; der gemeinsame Parser von clap (Richtlinien, leere Werte, die Zugriffssperre); `serve` über clap `command_spec::rest` |

- Die Tabelle ist die eine Definition: Die Man-Pages (`cli/man`), die CLI-Spec (`specs/run/cli/cli.yaml`) und die atomaren Karten (`specs/run/wf/atomic`) werden aus ihr erzeugt.

## Die Objekte

| Objekt | Identität | Was es trägt |
|---|---|---|
| Host | `host:<name>` | eine verwaltete Maschine — Bare Metal oder selbst eine VM — mit ihren Verbindungen und Labels; das Asset selbst liegt in asum, vift hält seine Verwaltungsbindung |
| Plattform oder Engine | `<scheme>://<host-or-endpoint>[/<scope>]` | eine Provider-Instanz eines Mitglieds: ein Hypervisor oder eine VM-Plattform (vvft), eine OCI- oder Systemcontainer-Engine (vcft) |
| Workload (nur lesende Vereinigung) | die URI des Mitglieds | jede VM und jeder Container jeder registrierten Plattform, mit ihrer Art: vm · oci · system · sandbox · hpc · wasm |

- Ein Objektkommando nennt sein Objekt mit dessen eigenem Wort (`show platform --platform <uri>`, `create container --container <uri>`); das Schema der URI ist die Art der Plattform oder Engine, daher hat kein Kommando ein `--kind`.
- `--source` erscheint nur, wo ein Kommando eine Richtung hat (eine Vorlage aus einer VM, eine Image-Kopie).

## Ein Provider, mehrere Nutzer

- Der Client eines Providers liegt an genau einem Ort: bei dem Mitglied, dessen Zweck es ist, ihn zu steuern; die Suite hat keinen. Incus ist die Ausnahme: vvft steuert seine VMs und vcft seine Container, jeder mit eigenem Client.
- Andere Familien steuern ihre eigenen Teile bei (Wiederherstellungsziele und Drill-Sandboxen von prot, Snapshots von snap, Discoverer von disc, Extraktion von extr, Aufgabenlaufzeiten von wlen) und bauen mit diesem Client-Crate.
- Workloads, die AO selbst gehören, sind markiert (`ao.owner=<family>`, `ao.run=<id>`), werden nur lesend mit ihrem Eigentümer gelistet und sind außer Reichweite der Grants auf Workloads der Kunden.

## Rechte

- Jede Operation ist durch eine Berechtigung gesperrt, dieselbe auf CLI, REST und GUI: read, change, operate, configure, provider-admin, provider-operator, approve und console für interaktiven Zugriff (operate, bis es die Berechtigung console gibt).
- Der Geltungsbereich eines Grants ist `ao:vift:<object-kind>:<uri>`, daher kann ein Grant auf einen Host, eine Plattform oder ein Label eingeengt werden.
- Zerstörende Operationen auf Workloads mit dem Label env=prod brauchen die Freigabe einer zweiten Person.
- Nur anhängbare Aufzeichnungen (Ereignisse, das Audit der Power-Operationen, Läufe) haben kein Ändern und kein Löschen.

## Die Grenzen

| Nicht in VIFT | Eigentümer |
|---|---|
| Backup, Wiederherstellung, Recovery, Archiv und Restore-Drills von VMs und Containern | prot |
| Snapshots für Storage-Konsistenz, die während eines pack gehalten werden | snap |
| Discovery-Durchläufe unbekannter Bestände | disc |
| das Asset-Register (Hosts, VMs, Systemcontainer, Registries als Assets) | asum, geschrieben über asim |
| plattformübergreifende Migration (V2V), Re-Platforming von Containern | migr |
| Ausführen der eigenen Workloads von AO, Batch-HPC-Jobs | wlen |
| Patchen und Konfigurieren von Gästen | iclm |
| Zustandsprüfungen, Auslöser, SLA | moni |
| Metriken, Logs, Dashboards | obsv |
| Zustellung von Benachrichtigungen | ntfr |
| Workflows und Zeitpläne | wfen |
| Kubernetes-Clusterverwaltung | niemand — Kubernetes ist nur ein Provider; die Pods eines Knotens werden über CRI gelesen |
| Archivcontainer in Paketen | pkct |

## Diagramme

- Jedes Bild ist eine Ansicht des erzeugten LikeC4-Modells (`aoex diag`), nie eine Zeichnung: der Kontext aus `REPOS.toml`, `family-deps.yaml` und `supporting-products.yaml`, die Schritte einer Karte aus `specs/run/wf`.
- Auf der Doku-Site ist ein Bild live, und die Schritte einer Karte werden mit Previous und Next unter dem Bild durchlaufen; die Word- und PDF-Zwillinge drucken dieselbe Ansicht.
- Dieselben Ansichten, verbunden mit dem Bestand, den disc entdeckt hat — die Assets, an denen die Familie arbeitet, nach Provider-Klasse —, sind das Fenster „Diagrams“ der GUI (`aoex diag refresh`).

<!-- diag:view fam_vift -->
![vift: Kontext — die Familien, die es braucht und ausführt, seine Engines und seine unterstützenden Produkte](../diagrams/likec4/fam_vift.svg)

![aoex vift members: die Schritte der Karte (Ablauf)](../diagrams/likec4/flow_vift_members.svg)

![aoex vift check: die Schritte der Karte (Ablauf)](../diagrams/likec4/flow_vift_check.svg)

- Die Suite: ihre Mitglieder und was sie außerhalb davon brauchen (C4).

<!-- diag:view suite_vift -->
![Suite vift — ihre Mitglieder und was sie brauchen](../diagrams/likec4/suite_vift.svg)

- Als UML-Komponente: was sie nutzt, wer sie nutzt, die Daemons, die sie mitbringt.

<!-- diag:view uml_component_vift -->
![UML: vift — Komponenten](../diagrams/types/uml_component_vift.svg)

- Eine Karte als BPMN (ein gerichteter azyklischer Graph, DAG: kein Pfad führt zurück).

<!-- diag:view bpmn_vift_check -->
![BPMN: aoex vift check](../diagrams/types/bpmn_vift_check.svg)

- Das Mitglied vcft: sein Kontext (C4).

<!-- diag:view fam_vcft -->
![vcft — FT Container-Virtualisierung: Kontext](../diagrams/likec4/fam_vcft.svg)

- Das Mitglied vvft: sein Kontext (C4).

<!-- diag:view fam_vvft -->
![vvft — FT VM-Virtualisierung: Kontext](../diagrams/likec4/fam_vvft.svg)
