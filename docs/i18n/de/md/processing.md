---
kind: architecture
translated_from: {source: md/processing.md, sha256: 02f57fdc44d73116ee7845297dbf9c57928dec6ab86888b97e7d2958d9ae8021, lang: de}
---

# VIFT-Verarbeitung

## Wie jedes vift-Kommando verarbeitet wird, Schritt für Schritt, markiert als gebaut oder Ziel

*Zielgruppe: Ingenieure, Produktmanagement, Gutachter*

## Ein Aufruf heute (gebaut)

1. `aoex vift serve …` startet die REST-API (clap `command_spec::rest`) und sonst nichts.
2. Ein Aufruf, dessen Wörter ein Kommando einer späteren Phase nennen (und der keine Hilfe verlangt), wird sofort beantwortet: Meldung `VIFT1001E` mit der Phase, Exit 2; nichts wird weiter geparst, nichts läuft, keine Workload wird an wlen übergeben.
3. Jeder andere Aufruf geht durch den gemeinsamen Parser von clap: die Richtlinien (`set | get policy`, `--policy`), die leeren Werte, das Zugriffs-Gate, der Probelauf, die Übergabe eines zustandsändernden Kommandos an wlen.
4. Das Kommando läuft; jedes Kommando von vift ist gebaut. Ein Kommando des geschlossenen Teils antwortet in der offenen Edition mit `E501 not_in_edition`.
5. Ein Kommando antwortet mit einer katalogisierten Meldung (`VIFT<NNNN>`, stderr und die Meldungsdatei der Familie) und seinem Ergebnis auf stdout (`--output text|json`).

## Ein Verwaltungsaufruf (im Mitglied, dem vift ihn übergibt)

1. Die Ziel-URI wird aufgelöst: Ihr Schema nennt den Provider, ihr Host die Verbindung.
2. Die Rechte des Aufrufers werden für die Operation und ihren Geltungsbereich geprüft; eine zerstörende Operation auf env=prod wartet auf eine Genehmigung.
3. Die Parameter-Richtlinie des Kommandos füllt, was der Aufruf nicht setzt (Größen, Vertrauen in Images).
4. Der Client des Providers ruft die Plattform oder Engine auf (zuerst ihre API, ihre CLI als Ausweichweg; Secrets über Umgebung oder Datei, nie auf der Kommandozeile).
5. Das Ergebnis ist eine katalogisierte Meldung, ein JSON-Ergebnis, ein Ereignis (msgh, zugestellt über Routen von ntfr) und beim Anlegen oder Löschen eines Assets eine Übernahme in asim.
6. Der Live-Zustand kommt aus den Ereignisströmen der Plattformen, wo sie einen haben, sonst durch Abfragen.

## Die zusammengesetzten Kommandos (Ziel, noch keine Karte)

| Karte | Schritte | Phase |
|---|---|---|
| `host-onboard` | vift add host → vift check host → disc-Durchlauf über den Host → Übernahme in asim → Plattformabfrage durch vvft/vcft → moni check bind | P4 |
| `host-retire` | `drain host` → vift remove host → asum retire | P4 |
