---
kind: manifesto
area: common
translated_from: {source: md/manifesto.md, sha256: 673e49a48c108fcc29ecfe1fb1f006d8bd3735cc12bdd0db252ff70c21b52469, lang: de}
---

# Das Manifest der AO-VM- und Containerverwaltung

*Virtuelle Maschinen und Container, gleich geführt.*

`vift` ist die fehlertolerante Virtualisierung von AO: Ihre Mitglieder halten die virtuellen Maschinen (vvft) und die Container (vcft), und die Suite hält, was beide teilen — die verwalteten Hosts, das Objektvokabular und die Endpunkt-URIs, die Plattform-Clients, die beiden dienen, die gemeinsame Bestandssicht und die Kommandos über beide Mitglieder. Sie steht unter dem AO-Manifest und dem Suite-Credo. Bei dieser Arbeit haben wir zu schätzen gelernt:

- **Einen Bestand an Workloads** mehr als eine Konsole je Plattform
- **Den Host als gemeinsamen Boden** mehr als zwei Inventare derselben Maschine
- **Dieselben Kommandos für eine VM und einen Container** mehr als einen Dialekt für jedes
- **Ehrliche Phasen** mehr als ein Kommando, das nur so tut

## Thesen

- **1** Eine virtuelle Maschine und ein Container sind beide Workloads auf einem Host.
  - **1.1** Sie werden mit denselben Worten gestartet, gestoppt, per Snapshot gesichert, verschoben und außer Betrieb genommen.
  - **1.2** Wo sie sich unterscheiden, sagt es das Mitglied; wo sie gleich sind, sagt es die Suite einmal.
- **2** Die Suite hält keine VMs und keine Container. vvft hält die einen, vcft die anderen.
  - **2.1** Die gemeinsame Sicht liest beide Mitglieder; sie kopiert keines.
- **3** Der Host ist, was beide Mitglieder teilen.
  - **3.1** Ein Host wird einmal aufgenommen, einmal beschriftet und ist beiden bekannt.
  - **3.2** Drain und Außerbetriebnahme werden über beide Mitglieder geplant, damit nichts auf einem Host vergessen wird.
- **4** Eine Plattform, die beiden Mitgliedern dient, hat einen Client, in der Suite.
  - **4.1** Incus, Proxmox VE und die OCI Distribution API werden nicht zweimal geschrieben.
- **5** Kapazität wird je Host gelesen, über VMs und Container zusammen.
- **6** Jede Aktion auf einer Workload ist eine Aktivität auf den AO-Ausführungs-Engines, mit den Rechten, Richtlinien, Benachrichtigungen und dem Audit von AO.
- **7** Ein Kommando, das nicht gebaut ist, sagt das, mit seiner Phase, und tut nichts.
  - **7.1** Die Suite wächst in Phasen; sie beansprucht nie eine Phase, die sie nicht erreicht hat.

## Maximen

1. *Zwei Inventare eines Hosts sind zwei Meinungen über ihn.*
2. *Die Workload, die auf einem geleerten Host vergessen wurde, findet der Ausfall.*
