---
kind: analysis
translated_from: {source: md/gap-analysis.md, sha256: e12a088c85afa15d5fed0da32f56f6766af85b9fc2c199814bb527c2a4950c38, lang: de}
---

# VIFT-Lückenanalyse

## AO fault-tolerant virtualisation im Vergleich mit 9 Produkten

*Zielgruppe: Produktmanagement und Sales Engineering für vift, die Autoren von why-we-win.md für vift*

## 1. Umfang und Methode

### 1.1 Die Umfangsregel

- Ein Wettbewerber wird nur dort verglichen, wo sein Umfang passt; eine Zeile außerhalb des Umfangs eines Produkts ist entfällt, mit dem Grund.
- Die Zeilen der Suite sind die, die beide Mitglieder umfassen: VMs und Container in einer Ansicht, die verwalteten Hosts, Kapazität je Host, zusammengeführte Ereignisse, Suche über die Mitglieder, Aufnahme und Leeren von Hosts.
- Ein Wettbewerber, der nur VMs (vCenter, Prism) oder nur Container (Portainer) verwaltet, wird bei der Hälfte verglichen, die er abdeckt; die andere Hälfte ist entfällt.
- Rancher und OpenShift werden nur bei den Zeilen auf Knotenebene und den VM-Zeilen verglichen: Die Verwaltung von Kubernetes-Clustern liegt außerhalb des Umfangs von AO.
- Die Zeilen der Mitglieder (VM-Lebenszyklus, Container-Lebenszyklus, Images) stehen in [`vvft/docs/md/gap-analysis.md`](../../../vvft/docs/md/gap-analysis.md) und [`vcft/docs/md/gap-analysis.md`](../../../vcft/docs/md/gap-analysis.md).

### 1.2 Wie die Zellen gefüllt werden

- Bewertungen: voll, voll†, teilweise, fehlt, zu prüfen.
- Die Spalte vift sagt, was gebaut ist; eine nicht gebaute Zeile wird mit fehlt bewertet.
- Die Zellen der Wettbewerber sind zu prüfen: Die Recherche mit Quellen je Produkt ist nicht gemacht; eine Zelle wird nur mit einer Quelle gefüllt.
- Die Lizenzstufe, von der eine Zelle abhängt, wird in der Zelle genannt (eine Community- oder Business-Edition).

## 2. Funktionsmatrix

### 2.1 Die eigenen Zeilen von vift

| Zeile | Fähigkeit | vift | VMware vCenter / Aria | Nutanix Prism | Proxmox VE | Cockpit | Incus UI | Portainer | Rancher | OpenShift console | HPE Morpheus |
|---|---|---|---|---|---|---|---|---|---|---|---|
| V1 | Eine Oberfläche über mehrere VM-Plattformen und Container-Engines | **teilweise** — `list platforms`, `show platform`, `inventory`: eine Liste beider Mitglieder aus dem Bestandsinventar; kein gemeinsamer Plattform-Client in der Suite | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| V2 | VMs und Container in einem Inventar, mit Art, Host, Zustand, Eigentümer | **voll** — `aoex estm list workloads` | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| V3 | Verwaltete Hosts als Objekte (Verbindungen, Labels, welche Plattformen dort laufen) | **teilweise** — `add | update | remove | list | show | check host`: das Register, seine Labels, die Plattformen auf einem Host; der Host an sein asum-Asset gebunden (`--asset` per ID, Code oder Seriennummer, gehalten über seine ID; ein Asset, ein Host; `show host` liest seinen Namen, seine Klasse und seine Lücken aus asum) | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| V4 | Kapazität je Host, VMs und Container zusammen | **voll** — `capacity`: die Knoten des Bestands, wie ihre Erfassung sie gemessen hat, und die Hosts, die nur über die API einer Plattform (Proxmox VE, vSphere, Nutanix) erreicht werden, wie die Plattform sie nennt, als nicht gemessen gekennzeichnet; `--host` findet beide | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| V5 | Zusammengeführter Live-Ereignisstrom über Plattformen und Engines | **teilweise** — `events`: die Ereignisdatensätze beider Mitglieder (was jedes getan, abgewiesen und von einer libvirt-Plattform gehört hat, der vvft folgt) in einer zeitlichen Reihenfolge, jeder mit seinem Mitglied, nach Host; `--follow` fragt beide alle zwei Sekunden erneut; die eigenen Ereignisse einer Plattform oder Engine sind nur darin, wo ein Mitglied ihnen folgt (vvft A2, vcft C18) | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| V6 | Suche über VMs und Container nach Name, Label, Image, Adresse | **voll** — `search`: Name, Label, Image, Port, Knoten und die Adressen, die eine VM innen hat (bei einer laufenden libvirt-VM aus den Leases ihres Netzes oder der ARP-Tabelle des Hosts; die Zeile einer Familie trägt ihre eigenen) | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| V7 | Aufnahme eines Hosts als ein Workflow (registrieren, prüfen, erkennen, übernehmen, abfragen, überwachen) | **fehlt** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| V8 | Leeren und Außerbetriebnahme eines Hosts mit einem Genehmigungs-Gate | **voll** — `drain host`, `undrain host`, `retire host` (vift.enterprise): Die VMs ziehen über vvft um, die Container und Pods über vcft, was bleibt, wird mit dem Grund genannt, der Host nimmt nichts Neues an; ein Host mit dem Label env=prod nur mit einer Genehmigung | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| V9 | Die eigenen Workloads von AO markiert, nicht versteckt (Eigentümerspalte) | **voll** — `inventory`: Jede Zeile sagt, wem sie gehört (`owned_by`, die Spalten OWNER und WHOSE), nach ihrem Eigentümerfeld — das Label `ao.owner=<family>` oder der Eigentümer `ao`, gesetzt mit `aoex estm set owner` — und nur dort nach ihrer Klasse, wo sie keinen nennt; `--owner ao | customer` folgt dem | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| V10 | Rechte je Operation und Geltungsbereich, gleich in CLI, REST und GUI | **fehlt** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| V11 | Anwenden eines Sollzustands mit einem Diff als Probelauf | **fehlt** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| V12 | Platzierungsempfehlung mit ihren Gründen | **voll** — `advise placement` (vift.enterprise): jeder Host gereiht nach der Kapazität aus dem Inventar und den Platzierungsregeln, jeder mit seinen Gründen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| V13 | Suche und Bericht über mehrere Bestände | **voll** — `search estates`, `report estates` (vift.enterprise): jede Zeile mit ihrem Bestand, ein Bestand, der nicht antwortet, wird genannt | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| V14 | Platzierungsregeln: Workloads getrennt oder zusammen, auf oder neben Hosts, muss oder soll | **teilweise** — `create placement-rule`, `delete placement-rule`, `list placement-rules`, `check placement` (vift.enterprise): eingehalten vom Leeren, vom Ausgleich und von der Empfehlung; ein Failover und ein Anlegen von Hand fragen sie nicht | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| V15 | Lastausgleich über Hosts | **voll** — `balance hosts` (vift.enterprise): zuerst gebrochene Regeln, dann die Umzüge, die die Last von vCPU und Speicher ausgleichen, jeder geprüft, bevor er ausgeführt wird; von Hand oder nach Zeitplan | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |

### 2.2 Die Standard-Zeilengruppen

- Die Gruppen und ihre IDs: [`ao/docs/md/gap-analysis-standard-rows.md`](../../../ao/docs/md/gap-analysis-standard-rows.md).
- Ziele für Benachrichtigungen (N1–N26): vift löst noch keine eigenen Ereignisse aus, daher ist seine einzige Meldung die eines Laufs — teilweise, wo der Benachrichtiger ntfr das Ziel hat, fehlt, wo ntfr es nicht hat.
- User Exits (UX1–UX9): die Exit-Punkte des gemeinsamen Parsers; jedes Kommando ist gebaut; die Exit-Punkte umschließen jedes von ihnen.
- Laufbeschränkungen (RC1–RC6): Jedes Kommando läuft unter wlen wie das jeder Familie; bewertet als die gemeinsame Schicht der Flotte.
- Ereigniskorrelation (EC1–EC6): fehlt — `events` führt die Ereignisdatensätze der Mitglieder zusammen, es korreliert sie nicht.
- Lernen und Erfüllung (LF): Werte, keine Bewertungen; LF4, LF5 und LF7.1 mit ihren Belegen in §2.3.

| Zeile | Fähigkeit | vift | VMware vCenter / Aria | Nutanix Prism | Proxmox VE | Cockpit | Incus UI | Portainer | Rancher | OpenShift console | HPE Morpheus |
|---|---|---|---|---|---|---|---|---|---|---|---|
| N1 | E-Mail-Benachrichtigungen (SMTP) | **teilweise** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| N2 | Generischer ausgehender Webhook (JSON POST) | **teilweise** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| N3 | Slack | **teilweise** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| N4 | Microsoft Teams | **teilweise** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| N5 | Mattermost | **teilweise** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| N6 | Google Chat | **fehlt** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| N7 | Matrix | **teilweise** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| N8 | Rocket.Chat | **fehlt** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| N9 | Discord | **fehlt** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| N10 | Telegram | **fehlt** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| N11 | PagerDuty | **teilweise** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| N12 | Opsgenie- / Jira-Service-Management-Alarme | **teilweise** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| N13 | Splunk On-Call (VictorOps) | **fehlt** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| N14 | SMS | **teilweise** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| N15 | Mobile Push (ntfy, Gotify, eigene App) | **teilweise** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| N16 | Prometheus Alertmanager | **teilweise** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| N17 | Syslog / CEF | **teilweise** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| N18 | Splunk HEC (HTTP Event Collector) | **fehlt** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| N19 | SNMP-Trap | **fehlt** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| N20 | ServiceNow-Incident | **fehlt** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| N21 | Jira-Issue | **fehlt** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| N22 | Eigener Incident-Datensatz (AO: ein icsf-Incident; anderswo: das eigene Incident- oder ITSM-Modul des Produkts) | **teilweise** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| N23 | Routing je Familie oder Bereich, Ereignis, Schweregrad und Job | **teilweise** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| N24 | Eskalation und Bereitschaft (zeitbasierte Stufen, Bereitschaftspläne) | **teilweise** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| N25 | Bestätigen / Auflösen zurück (wechselseitig mit dem Ziel) | **teilweise** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| N26 | Drosselung / Deduplizierung von Benachrichtigungen | **teilweise** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| UX1 | Benannte, dokumentierte Exit-Punkte zu Zeitpunkten der Operationen des Produkts (davor, danach, bei Fehler) | **teilweise** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| UX2 | Ein No-Code-Exit: eine vorhandene Operation, ein Job oder Workflow des Produkts, an einen Exit-Punkt gehängt, mit seinen Parametern | **teilweise** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| UX3 | Bedingungen, wann ein Exit auslöst (Richtlinie oder Job, Ergebnis, Zeitfenster, Felder) | **teilweise** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| UX4 | Ein `before`-Exit kann die Operation per Veto stoppen, mit einer Meldung, die der Betreiber sieht | **teilweise** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| UX5 | Der Exit wird wie die Arbeit selbst gesteuert: Rechte zum Anhängen, Genehmigung durch eine zweite Person, ein Audit-Datensatz, ein eigener Laufdatensatz, Wiederholungen, Timeout | **teilweise** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| UX6 | Skript-Exit (Shell, PowerShell, Python) mit Timeout | **fehlt** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| UX7 | Skript-Exit isoliert: Sandbox, Ressourcengrenzen, Einschränkungen für Netzwerk und Dateisystem | **fehlt** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| UX8 | Exits als Daten in Schichten konfiguriert (bestandsweit und je Produkt), über GUI, CLI und API | **teilweise** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| UX9 | Erweiterung auf Code-Ebene: SDK, Plug-ins, Provider, eigene Knoten- oder Job-Typen | **teilweise** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| RC1 | Zeitgrenze je Schritt | **teilweise** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| RC2 | Ressourcengrenzen je Schritt (CPU, Speicher, GPU, Platzierung) | **teilweise** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| RC3 | Eine Deklaration für Zeit und Ressourcen | **teilweise** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| RC4 | Eine durchsetzende Instanz für Workflow-Schritte und für Kommandos, die allein laufen | **voll** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| RC5 | Die Grenzen sichtbar bei der Arbeit | **voll** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| RC6 | Der Endgrund je Schritt | **voll** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| EC1 | Deduplizierung: Wiederholte Ereignisse derselben Quelle bzw. desselben Schlüssels werden ein Ereignis, mit Anzahl / erstmals / zuletzt gesehen | **fehlt** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| EC2 | Regelbasierte Gruppierung über Quellen und Assets hinweg (Treffer, Schlüssel, Zeitfenster) | **fehlt** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| EC3 | Topologiebewusst Ursache / Symptom: Die Ereignisse eines Abhängigen werden unter der Grundursache gruppiert | **fehlt** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| EC4 | Ständige Korrelation über den Live-Strom (nicht nur ein einmaliges Kommando) | **fehlt** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| EC5 | Eine Benachrichtigung / ein Ticket je korreliertem Ereignis, nicht je Mitglied | **fehlt** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| EC6 | Korrelierte Ereignisse mit ihren Mitgliedern sichtbar: CLI- und GUI-Ansicht, Drill-down zu den Mitgliedern | **fehlt** | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| | **Lernen und Erfüllung** (Werte, keine Bewertungen) | |  |  |  |  |  |  |  |  |  |
| LF1 | Konzepte vor einem ersten Lauf | **2** (die Tätigkeit, ihre Parameter) | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| LF2.1 | GUI: jede VM und jeden Container eines Hosts listen | nicht gemessen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| LF3.1 | CLI: jede VM und jeden Container eines Hosts listen | `aoex vift inventory --host host:<name>` | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| LF4 | Lernzeit: offizielle Schulung bis zum Niveau Operator (Administrator) | Operator: kein Virtualisierungskurs dieses Niveaus — die Operator-Kurse der Plattform AO101 1 h 43 min + AO121 1 h 52 min + AO122 1 h 13 min = 4 h 48 min (GUI und Kommandozeile; AO Academy); Administrator: kein eigener Kurs | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| LF5 | Vor dem Lauf verhinderte (E1–E8), danach geprüfte Fehler (V) | **7 von 8** (E1–E5, E7, E8) und V — §2.3; E6 gilt nicht: kein Kommando von vift nimmt ein Secret | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| LF6 | Dieselbe Aktivität auf jeder Oberfläche (CLI · GUI · Workflow-Schritt · REST) | **4 von 4** für die gebauten Kommandos — eine Tabelle, eine Karte | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |
| LF7.1 | Nebenschritte für den ersten Lauf | a 2 · b 1 · c 0, riskant 0 — §2.3 | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen | zu prüfen |

### 2.3 Die Lernwerte

- Die Methode und die acht Fehlerklassen: [`ao/docs/md/learning-and-fulfilment.md`](../../../ao/docs/md/learning-and-fulfilment.md).
- Die gemessene Tätigkeit (LF2.1, LF3.1, LF5, LF7.1): jede VM und jeden Container eines Hosts auflisten.

**LF4 — Lernzeit.**

- Die AO Academy hat keinen Kurs über virtuelle Maschinen und Container auf dem Niveau Operator oder Administrator.
- Was ein Operator von vift heute belegt, sind die Kurse der Plattform: AO101 (1 h 43 min), AO121 Operating AO from the GUI (1 h 52 min), AO122 The aoex command line for operators (1 h 13 min) — 4 h 48 min.
- Der Kurskatalog: [`acds/docs/md/curriculum.md`](../../../acds/docs/md/curriculum.md).

**LF5 — vor dem Lauf verhinderte, danach geprüfte Fehler.**

| Klasse | Was vift ablehnt oder anbietet | Wo |
|---|---|---|
| E1 ein fehlendes Muss | ein Kommando ohne sein Muss (`show host` ohne `--name`, `search` ohne `--text`, `advise placement` ohne `--memory`) startet nie | `Takes::Must` der Kommandotabelle (`lib/core/src/surface.rs`), 8002E des gemeinsamen Parsers |
| E2 ein unbekannter Parameter | ein Flag, das das Kommando nicht hat, wird abgelehnt, Exit 2 | `lib/core/src/surface.rs`, Testhelfer `built` (`--no-such-flag` für jedes gebaute Kommando abgelehnt) |
| E3 ein falscher Wert | `--output` außerhalb von text und json, `--owner` außerhalb von customer und ao, ein Hostname mit anderen Zeichen, `--limit 0`, `--duration soon`, ein Label, das kein k=v ist, eine Asset-Referenz, die keine ID, kein Code und keine Seriennummer ist | `cli/src/hosts.rs` (`host_name`, `labels`, `asset_ref`, `passes`), `cli/src/events.rs` (`limit_of`, `duration_of`) |
| E4 ein falscher Endpunkt oder ein falsches Paar | eine Container-Engine als Plattform von `create vm`, eine VM-Plattform in `create container`: namentlich abgelehnt, bevor das Mitglied aufgerufen wird | `cli/src/main.rs` (`handover`) |
| E5 ein Ziel, das die Änderung nicht annehmen kann | ein zweimal registrierter Host, ein an einen anderen Host gebundenes Asset, `remove host`, solange das Inventar Workloads darauf listet oder nicht antwortet, `retire host`, solange ein Workload übrig ist | `cli/src/hosts.rs` (`add`, `bind`, `remove`); `hosts-and-estates.md` |
| E6 ein Secret als Wert übergeben | gilt nicht: Kein Kommando von vift nimmt ein Secret; die Verbindungen eines Hosts sind Namen von Plattformen, die bei den Mitgliedern registriert sind | `lib/core/src/surface.rs` (`CONNECTION`) |
| E7 eine Prüfung ohne Lauf | `--dry-run true` an jeder Änderung (`add`, `update`, `remove host`, `create vm`, `create container`, drain, undrain, retire, balance, die Platzierungsregeln, die Bestände): die Aufrufe an die Mitglieder und der Zustand jetzt, nichts geändert; `advise placement` und `check placement` ändern nichts | die Einträge von vift im Dry-Run-Register; `cli/tests/dry_run_latch.rs` |
| E8 vier Augen | drain, retire und balance eines Hosts mit dem Label env=prod laufen nur mit der Genehmigung einer zweiten Person (vift.enterprise) | `cli/src/main.rs` (`needs_approval`) |
| V nach dem Lauf | `check host` (die Adresse und jede Verbindung antworten), `check placement` (jede Regel gilt dort, wo jetzt alles läuft), die Liste des drain mit dem, was blieb, und jedem Grund | `cli/src/hosts.rs` (`check`); `hosts-and-estates.md` |

**LF7.1 — Nebenschritte für den ersten Lauf.**

| # | Nebenschritt | Klasse |
|---|---|---|
| 1 | `aoex install --family vift` — ein Kommando | b |
| 2 | die Mitglieder vvft und vcft und das Inventar estm kommen mit (`repo.conf` `DEP_FAMILIES`) | a |
| 3 | die Erfassung des Knotens: der Zeitplan `estm-collect` von estm liest jeden Knoten alle 5 Minuten; ein noch nicht erfasster Knoten wird beim Aufruf gelesen | a |

- Für die Tätigkeit muss kein Host registriert sein: `--host` nimmt einen Knoten des Bestands mit seinem Namen.
- Keine Datei wird von Hand geschrieben und kein anderes Werkzeug ist nötig: 0 der Klasse c, 0 riskant.
- Eine Plattform jenseits der eigenen Knoten fügt ein Kommando der Klasse b hinzu (`aoex vift vvft add platform`).

## 3. Lücken — wo vift im Rückstand ist

- Die eigenen Zeilen von vift: 15 — 8 voll (V2, V4, V6, V8, V9, V12, V13, V15), 4 teilweise (V1, V3, V5, V14), 3 fehlen (V7, V10, V11).
- Im Rückstand: Der Ereignisstrom sind die erneut abgefragten Datensätze der Mitglieder, nicht die eigenen Ströme der Plattformen (V5); Rechte je Operation und Geltungsbereich sind allein das Zugriffs-Gate der Flotte (V10); die Aufnahme eines Hosts als ein Workflow (V7) und das Anwenden eines Sollzustands (V11) sind nicht gebaut.

## 4. Ausstehende Funktionen (Ziel)

- Ein Tätigkeitsmodell auf jeder Oberfläche: Eine VM- oder Container-Operation ist dasselbe Kommando in der CLI, ein REST-Aufruf, eine GUI-Aktion und ein Workflow-Schritt, geschützt durch dieselbe Berechtigung.
- Ein Client je Plattform, geteilt von den Familien, die ihn brauchen (Datensicherung, Snapshots, Discovery, Extraktion), mit den eigenen Workloads von AO markiert, nicht versteckt.
- Richtlinien als Parametersätze: Größen und Vertrauen in Images sind Richtlinien der Kommandos, keine eigenen Objekte.
