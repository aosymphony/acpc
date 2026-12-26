---
translated_from: {source: ../README.md, sha256: 02ce9df9940f12153915e84c2b316203a5169580da973737de644ecf6b48d7a6, lang: de}
---

# acpc — AO Academy, Partnerzertifizierung

**Die Partnerzertifizierung von AO, als Daten: worin sich die Mitarbeiter eines Partners zertifizieren, wie die Prüfung gezogen und bewertet wird und was eine Partnerorganisation nach ihren zertifizierten Mitarbeitern ist.** acpc — die Partnerzertifizierung von AO Academy, ein Mitglied der Lern-Suite [acds](../acds/README.md) — hält drei Zertifizierungen nach Niveau (AOCP-OPR Operator, AOCP-ADM Administrator, AOCP-ADV Advanced), jede mit den Kursen dahinter, was zuerst gehalten werden muss, wie lange ein Zertifikat gilt und wie es erneuert wird; eine Prüfung pro Zertifizierung — einen schriftlichen Bogen, mit einem Seed aus Fragenpools gezogen und gegen eine Bestehensgrenze bewertet, und praktische Aufgaben, bewertet von einem `aoex`-Kommando; die Partnerstufen nach zertifizierten Mitarbeitern (die zertifizierte Stufe übernimmt den First-Level-Support ihrer Kunden); und den Partnerkurs für den First-Level-Support AOP121.

> **Produkt · Mitglied von acds · Zertifizierung** · Oberflächen: **CLI** (`aoex-acpc`) + **Bibliothek** (`acpc-lib`)

Das Material handelt von den Familien und ist aus ihren Dokumenten gebaut; die
Dokumente bleiben in ihren Familien. Das Format, die Prüfung und die Darstellungen der Kommandos
gehören der Suite (`acds-lib`); das Vokabular — Niveaus, Zweige,
Zielgruppen — gehört der Suite und ist mit ihr eingebaut.

## Was darin ist

| | wo | was |
|---|---|---|
| Zertifizierungen und Stufen | `specs/catalogs/certification/certifications.yaml` | die Partnerstufen (die zertifizierten Mitarbeiter, die jede braucht, First-Level-Support) und die Zertifizierungen (Niveau, Kurse, Anforderungen, Prüfung, Gültigkeit, Rezertifizierung) |
| Prüfungen | `specs/catalogs/certification/exams/<exam>.yaml` | der schriftliche Teil (Fragenpools mit ihren Antworten und Quellen, die Ziehungen, die Zeit, die Bestehensgrenze) und die praktischen Aufgaben mit ihren Prüfungen |
| Partnerkurs | `specs/catalogs/curriculum/courses/AOP121.yaml` | First-Level-Support: den Fall eines Kunden aufnehmen, seine Belege lesen, ihn lösen oder eskalieren |
| wie es funktioniert | [docs/md/certification.md](docs/md/certification.md) | die Zertifizierungen, die Prüfungen, die Stufen |
| Kurskatalog | [docs/md/curriculum.md](docs/md/curriculum.md) | erzeugt von `acds/scripts/gen-curriculum.py --member acpc` |
| Ergebnisbeispiel | `specs/example/wf/acpc-partner-certification.yaml` | das Material der Partnerzertifizierung als Dokumente: der Partnerplan einer Stufe, der Plan einer Zertifizierung, der Support-Kurs AOP121 als Schulungsmaterial, ein Übungsbogen, nach `$AO_DATA/acpc/example/partner-certification` — die Ergebnisse des Laufs (Results → Outputs) |

## Das Kommando

| Kommando | was es tut |
|---|---|
| `aoex acpc list curricula [--level L] [--track T] [--audience A] [--lessons true]` | die Kurse nach Niveau — Code, Zweig, Lektionen, Zeit, Titel, Zielgruppe; `--lessons` listet die Lektionen |
| `aoex acpc show curriculum <id>` | einen Kurs (seine Gliederung), ein Modul oder eine Lektion vollständig: Lernziele, Familien, Voraussetzungen, Quellen, das Lab oder das Quiz |
| `aoex acpc outline curriculum <course> [--out FILE]` | einen Kurs als Dokument (Markdown): seine Module und Lektionen mit Lernzielen, Familien und Quellen, Aufbau, Aufgaben und Prüfung jedes Labs, die Fragen jedes Quiz — nie eine Antwort; geschrieben nach `--out`, sonst ausgegeben |
| `aoex acpc show lab <lab>` | ein Lab: sein Aufbau, seine Aufgaben und die Prüfung, die es bewertet |
| `aoex acpc check lab <lab> [--lab-dir DIR] [--aoex PATH] [--dry-run true]` | ein Lab BEWERTEN: sein Prüfkommando läuft mit `LAB` auf das Lab-Verzeichnis gesetzt (Vorgabe `$AO_DATA/acpc/labs/<lab>`), das angegebene aoex zuerst im PATH; bestanden endet mit 0, nicht bestanden mit 1 |
| `aoex acpc list certifications` | die Zertifizierungen (Niveau, Prüfung, Kurse, Gültigkeit) und die Partnerstufen |
| `aoex acpc show certification <certification>` | eine Zertifizierung vollständig |
| `aoex acpc certification plan <certification\|tier> [--fleet-root DIR] [--out FILE]` | den Zertifizierungsplan als Dokument (Markdown): was zuerst gehalten werden muss, die Kurse der Reihe nach mit ihren Lektionen und ihrer Zeit (gelesen aus dem Mitglied, das sie in der Flotte hält), der schriftliche und der praktische Teil der Prüfung, die Gültigkeit und die Erneuerung, die Stufen, für die sie zählt; für eine Partnerstufe die zertifizierten Mitarbeiter, die sie braucht, und den Plan jeder Zertifizierung, die sie zählt |
| `aoex acpc show exam <exam>` | die Gliederung einer Prüfung: Zeit, Bestehensgrenze, die Fragen, die jeder Pool liefert, die praktischen Aufgaben und ihre Prüfungen — nie eine Frage oder eine Antwort |
| `aoex acpc draw exam <exam> --seed N` | einen Bogen: die Fragen, die der Seed auswählt, mit ihren Auswahlmöglichkeiten, nie die Antworten; derselbe Seed ergibt denselben Bogen |
| `aoex acpc grade exam --answers <sheet>` | ein Antwortblatt (`{exam, seed, answers: {<id>: <letter>}}`) gegen den Bogen BEWERTEN, den es nennt: die Punktzahl, die falschen oder fehlenden Fragen; bestanden endet mit 0, nicht bestanden mit 1 |
| `aoex acpc exam lab <exam> <task> [--lab-dir DIR] [--aoex PATH] [--dry-run true]` | eine praktische Aufgabe wie ein Lab BEWERTEN (Vorgabeverzeichnis `$AO_DATA/acpc/exams/<exam>/<task>`) |
| `aoex acpc create certificate --holder ID --certification C --sheet FILE [--task-passed T …] [--partner P]` | ein Zertifikat AUSSTELLEN: nur bei bestandenem Blatt, wenn jede praktische Aufgabe als bestanden genannt ist und jede verlangte Zertifizierung gehalten wird; ein zweites derselben Zertifizierung erneuert das erste |
| `aoex acpc revoke certificate <certificate> --reason TEXT` | ein Zertifikat widerrufen, mit dem Tag und dem Grund |
| `aoex acpc list certificates \| show certificate <certificate> \| list renewals [--within-days N]` | das Register: jedes Zertifikat mit seinem Zustand; die, die bald ablaufen |
| `aoex acpc list partners \| show partner <partner>` | die Partner mit der Stufe, berechnet aus ihren zertifizierten Mitarbeitern |
| `aoex acpc export badge <certificate> [--key REF] [--out FILE]` | das Zertifikat als Nachweis nach Open Badges 3.0, signiert, wenn ein Schlüssel genannt ist |
| `aoex acpc verify badge <file> [--public-key PEM]` | einen Nachweis prüfen: Signatur, Daten, Zustand im Register |
| `aoex acpc report items <exam> --sheets …` | wie jede Frage einer Prüfung über die bewerteten Blätter abschnitt |
| `aoex acpc check [--fleet-root DIR]` | DIE PRÜFUNG: der Katalog gegen sich selbst und gegen die Flotte (die Checkouts mit `--fleet-root`, sonst `$AO_HOME`) — die Zertifizierungen, Stufen und Prüfungen darin und die Kurse von actr, die er nennt, gelesen aus actr in der Flotte; Fehler enden mit 1 |
| `aoex acpc set \| get policy` | die Parameter-Richtlinien der Flotte (clap) |

Die meisten Kommandos nehmen `--output text|json`; `--catalogue DIR`
(`AO_ACPC_CATALOGUE`) liest eine andere Kopie des Katalogs als die
eingebaute. Einzelheiten: [docs/md/commands.md](docs/md/commands.md).

## Abhängigkeiten / Abhängige

- **rust-dependencies**: acds (`acds-lib`, `acds-embed`: das Format, die
  Prüfung, die Darstellungen, die Einbettung), clap (`command-spec`: der gemeinsame
  Parser, die Parameter-Richtlinie).
- **rust-dependents**: keine.
- **install**: actr (seine Kurse sind die Kurse der Zertifizierungen; die Prüfung liest sie aus der Installation).
- **wf-dependencies / wf-dependents**: keine. Der Katalog verweist als Daten auf die
  Dokumente und die Spezifikationen der CLI-Oberfläche der Familien.

## Status

Gebaut: drei Zertifizierungen mit ihren Prüfungen (34 Poolfragen, sechs praktische Aufgaben), drei Partnerstufen, der Kurs AOP121 (8 Lektionen); `acpc-lib`, `aoex acpc`, Man-Pages, die Dokument-Kommandos (`outline curriculum`, `certification plan`) und ihre Ergebnisse, das Beispiel `acpc-partner-certification`; die Spezifikation der CLI-Oberfläche, atomare Karten, die CLI-Szenarien; das Zertifikatsregister (ausgestellt bei bestandener Prüfung mit ihren praktischen Aufgaben und Voraussetzungen, erneuert, widerrufen), der Hinweis auf die Erneuerung mit der Release-Linie, die Partnerstufe, berechnet aus den zertifizierten Mitarbeitern, das Zertifikat als Nachweis nach Open Badges 3.0, als VC-JWT signiert und geprüft. Die Zahlen für Stufen und Monate sind der Vorschlag der Akademie. Ein Nachweis wird mit einer PEM-Schlüsseldatei signiert. **Noch nicht:** der Signaturschlüssel in OpenBao, Prüfungen in der GUI, Prüfungsaufsicht. Anleitungen: [Übersicht](docs/md/overview.md) ·
[Architektur](docs/md/architecture.md) · [Kommandos](docs/md/commands.md) ·
[Konfiguration](docs/md/configs.md) · [Curriculum](docs/md/curriculum.md) ·
der [Autorenleitfaden](../acds/docs/md/authoring-guide.md) der Suite.
