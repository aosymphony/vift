---
translated_from: {source: md/hosts-and-estates.md, sha256: d1f45289292d52a5792a94ad09062491f8f762ac6e3c57a2293553b89f915889, lang: de}
---

# Einen Host leeren und außer Betrieb nehmen, Platzierungsregeln, Lastausgleich, Platzierungsempfehlung, mehrere Bestände (das Add-on vift.enterprise)

Diese Kommandos kommen mit dem Add-on `vift.enterprise` (Enterprise-Edition).
Ohne das Add-on antwortet jedes mit `E501 not_in_edition`; die Open-Source-Suite (Inventar, Suche, Kapazität, Mitglieder) arbeitet wie bisher.
vift erreicht seine Mitglieder und das Inventar über deren eigene Kommandos (`aoex vvft …`, `aoex estm …`); es handelt nie selbst an einem Host.

## Einen Host leeren

```sh
aoex vift drain host --name host:kvm1 --dry-run true
aoex vift drain host --name host:kvm1 --copy-storage true
aoex vift drain host --name host:kvm1 --to host:kvm2
```

- Die Workloads auf dem Host und der Platz auf den anderen kommen aus dem Bestandsinventar (`aoex estm list workloads`, `aoex estm list capacity`).
- Der Host wird zuerst gehalten: vvft hält ihn in Wartung (`aoex vvft update host --maintenance on`), und im Datensatz von vift (`vift/enterprise.json` im Bestandsspeicher, für jeden Knoten derselbe; `$AO_DATA/vift` auf einem Knoten ohne ihn) wird er geleert: Nichts aus dieser Suite bringt eine Workload dorthin.
- Ein Host ohne VMs, den vvft nicht kennt, wird allein im Datensatz von vift gehalten.
- Dann zieht jede Workload, die dort läuft, um, die größte zuerst.
- Eine VM zieht über `aoex vvft migrate vm` um: live, wo ihre Plattform es kann.
- Ein Container zieht über `aoex vcft migrate container` um, ein Pod mit seinen Containern über `aoex vcft migrate pod`: auf dem anderen Host erzeugt, hier gestoppt, dort gestartet.
- Jede geht auf den Host, der die wenigsten Soll-Regeln bricht und danach am wenigsten ausgelastet ist, unter denen, die in Betrieb sind, den Speicher dafür haben (die Reserve `vift.placement.memory-reserve` bleibt frei) und die keine Muss-Regel verbietet.
- Das Mitglied prüft jeden Umzug, bevor er ausgeführt wird (sein eigener Probelauf); wo es abweist, wird der nächste Host gefragt.
- `--to` nennt den einen Host für alles. Ein Host, für den das Inventar keine Zahlen hat, bleibt den Prüfungen des Mitglieds überlassen.
- `--copy-storage` kopiert, was auf den eigenen Platten des Hosts liegt: die lokalen Platten einer VM, die Volumes eines Containers.
- `--discard-changes` lässt einen Container gehen, der in seine eigene Schicht geschrieben hat; ohne es bleibt der Container, und die Pfade werden genannt.
- Was bleibt, wird mit dem Grund gelistet: die Abweisung jedes Hosts, die eigenen Container von AO (ihre Familie zieht sie um), was nicht läuft (`--stopped` zieht es auch um), ein fehlgeschlagener Umzug.
- Ein fehlgeschlagener Umzug lässt die Workload, wo sie lief, wird nicht auf einem anderen Host versucht und beendet das Kommando nach den anderen Workloads mit Exit 1.
- Es läuft jeweils ein Leeren oder ein Ausgleich.
- `--dry-run` nennt jeden Umzug und das Kommando, das ihn ausführen würde, und behält nichts.
- Ein außer Betrieb genommener Host wird nicht erneut geleert.

## Vier-Augen-Prinzip

- Das Leeren, die Außerbetriebnahme oder der Ausgleich eines Hosts mit dem Label `env=prod` (`aoex vift update host --label env=prod`) läuft nur mit einer Genehmigung; ein Ausgleich aller Hosts ebenso, sobald einer von ihnen es ist.
- Ein Probelauf ändert nichts und braucht keine.

## Einen Host zurücknehmen

```sh
aoex vift undrain host --name host:kvm1
```

- vvft gibt den Host aus der Wartung frei (`aoex vvft update host --maintenance off`), und der Datensatz von vift lässt ihn gehen.
- Ein außer Betrieb genommener Host kommt nicht zurück.

## Einen Host außer Betrieb nehmen

```sh
aoex vift retire host --name host:kvm1
```

- Nur ein geleerter Host wird außer Betrieb genommen.
- Abgewiesen, solange das Inventar eine Workload auf dem Host listet: Die Antwort nennt jede.
- Ein außer Betrieb genommener Host nimmt endgültig nichts Neues an.

## Platzierungsregeln

```sh
aoex vift create placement-rule --name web --rule apart --workload "web*"
aoex vift create placement-rule --name shop --rule together --workload app=shop --strength should
aoex vift create placement-rule --name oracle --rule on --workload "ora*" --host host:kvm1 --host host:kvm2
aoex vift list placement-rules
aoex vift check placement
aoex vift delete placement-rule --name web
```

| `--rule` | Was sie sagt |
|---|---|
| `apart` | jede der Workloads ist auf einem anderen Host |
| `together` | alle sind auf einem Host |
| `on` | sie laufen nur auf den genannten Hosts |
| `off` | sie laufen nie auf den genannten Hosts |

- Eine Workload wird über ihren Namen (`*` steht für beliebige Zeichen) oder über ein Label (`k=v`) benannt; VMs, Container und Pods gleichermaßen.
- `must` (der Standard): Kein Umzug dieser Suite bricht sie. `should`: Sie wird eingehalten, wo ein anderer Host es tut.
- Eine Regel zieht von selbst nichts um: Beim Anlegen sagt sie, was sie jetzt bricht, `check placement` sagt es jederzeit (Exit 1, wenn eine Muss-Regel nicht gilt), `balance hosts` behebt es.
- `drain host`, `balance hosts` und `advise placement` halten die Regeln ein. Eine von Hand angelegte, gestartete oder umgezogene VM und ein Failover fragen sie nicht: `check placement` nennt, was dadurch gebrochen wurde.
- Die Workloads, die zusammenbleiben, verlassen einen geleerten Host nacheinander, die späteren zum Host der ersten.

## Die Hosts ausgleichen

```sh
aoex vift balance hosts --dry-run true
aoex vift balance hosts --limit 3
aoex vift balance hosts --host host:kvm1 --host host:kvm2 --threshold 10
```

- Die Last eines Hosts ist der höhere Füllstand seiner vCPUs und seines Speichers, in Prozent, aus der Kapazität des Inventars.
- Zuerst die Umzüge, die eine gebrochene Regel beheben: Muss vor Soll, die kleinste Workload zuerst.
- Dann, solange der am stärksten und der am wenigsten ausgelastete Host weiter auseinanderliegen als der Schwellwert (`vift.balance.threshold`), der eine Umzug, der sie am meisten angleicht; ein Umzug, der weniger als einen Punkt bringt, wird nicht ausgeführt.
- Eine umgezogene VM nimmt ihren Speicher mit und ihren Anteil an den vCPUs, die die VMs ihres Hosts beschäftigen.
- Jeder Umzug wird zuerst von seinem Mitglied geprüft; einer, den es abweist, wird mit dem Grund gelistet, und ein anderer wird gesucht.
- Eine Workload zieht in einem Lauf einmal um. Ein Lauf führt höchstens `vift.balance.limit` Umzüge aus (`--limit`); der nächste Lauf macht weiter.
- Ein fehlgeschlagener Umzug beendet den Lauf mit Exit 1: Die Umzüge danach waren auf ihm geplant.
- Nur VMs, außer `--kind container` oder `--kind pod` sagt mehr: Eine VM zieht live um, ein Container wird gestoppt und gestartet.
- Die eigenen Workloads von AO, Hosts, die geleert werden oder außer Betrieb sind, und Hosts, deren Inventar veraltet ist, bleiben unberührt; ein solcher Host wird genannt.
- Ein Lauf plant mit dem, was das Inventar zuletzt erfasst hat: Lassen Sie die Sammler zwischen zwei Läufen eine Runde drehen (Sammelintervall von `estm`).
- Ein regelmäßiger Ausgleich ist ein Zeitplan mit diesem Kommando.

## Platzierungsempfehlung

```sh
aoex vift advise placement --cpus 4 --memory 16GiB
aoex vift advise placement --memory 2GiB --kind container --output json
```

- Die Hosts kommen aus der Kapazität des Inventars (`aoex estm list capacity`).
- Ein Host passt, wenn seine freien vCPUs und sein freier Speicher die Workload fassen.
- Die passenden Hosts werden nach dem Speicher gereiht, der nach der Workload übrig bleibt, dann nach den übrigen vCPUs.
- Jeder Host hat seine Gründe: übrige vCPUs und übriger Speicher danach, die VMs und Container, die jetzt darauf sind.
- Ein Host, der nicht passt, wird mit dem Warum gelistet: zu wenige vCPUs, zu wenig Speicher, wird geleert oder ist außer Betrieb, sein Inventar veraltet.
- `--memory` nimmt eine Einheit (`16GiB`, `512MiB`); eine bloße Zahl wird abgewiesen.
- `--cpus` ist standardmäßig 1, `--kind` vm.
- `--name` und `--label` sagen, wie die Workload heißen wird: Ein Host, den eine Muss-Regel verbietet, passt nicht, einer, der eine Soll-Regel bricht, wird hinter den anderen gereiht.

## Mehrere Bestände

```sh
aoex vift define estate --name fra --via "ssh ops@fra-node1 aoex"
aoex vift list estates
aoex vift search estates --text web
aoex vift report estates --estate here --estate fra
aoex vift delete estate --name fra
```

- Ein Bestand ist ein Name und die Wörter, die sein `aoex` ausführen; `here` ist dieser Bestand.
- `search estates` stellt jedem Bestand die Suche des Inventars; jede Zeile trägt ihren Bestand.
- `report estates` gibt je Bestand: Hosts, VMs, Container, vCPUs und Speicher mit dem, was frei ist, und die geleerten oder außer Betrieb genommenen Hosts.
- Ein Bestand, der nicht antwortet, wird mit dem Grund genannt; die anderen werden trotzdem gezeigt.
- `--estate` (wiederholbar) beschränkt beide auf die genannten Bestände.
- `list estates` listet außerdem die geleerten und außer Betrieb genommenen Hosts dieses Bestands.

## Die GUI

Estate ▸ Governance ▸ Hosts drained or retired und Estates: die Listen und für jedes Kommando ein Formular, dessen Felder die Flags des Kommandos sind.

## Tests

- Unit-Tests in `cl/vift/lib/enterprise` gegen ein Stellvertreter-`aoex`, das das JSON des Inventars und der Mitglieder beantwortet und jeden Aufruf festhält; ein Scratch-AO_DATA; nie ein Host.
- Der Ausgleich auf zufälligen Beständen: Jeder Lauf endet, keine Muss-Regel bleibt gebrochen, kein Host wird über seine Reserve gefüllt.
- Das Vier-Augen-Prinzip des Binarys gegen ein Stellvertreter-usrm (`cl/vift/cli/tests/binary.rs`).
- Das Szenario `hosts-and-estates` führt die Kommandos gegen den Stellvertreter aus (`specs/test/cli/fixtures/stand-in-aoex.sh`).
