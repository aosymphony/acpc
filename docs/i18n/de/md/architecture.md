---
kind: architecture
translated_from: {source: md/architecture.md, sha256: 68de95c78c188e704aaddaaaa8c3c0f6b89557331bab4d4f7b9c62d913b9468e, lang: de}
---

# AO Academy, Partnerzertifizierung — Architektur

*Wie acpc gebaut ist: sein Katalog in seine Bibliothek kompiliert, Format, Prüfung und Darstellungen der Suite.*

| Teil | was es ist |
|---|---|
| `specs/catalogs/` | der Katalog — die Daten, die das Produkt sind |
| `acpc-lib` (`lib/`) | der Katalog, von seinem Build-Skript eingebaut (`acds-embed`), gelesen mit dem Vokabular der Suite (`acds_lib::Catalogue::member`) |
| `aoex-acpc` (`cli/`) | das Kommando: sein eigener clap-Baum; was es ausgibt, sind die Darstellungen der Suite (`acds_lib::render`) |

- Das Vokabular (Niveaus, Zweige, Zielgruppen, die Präfixe der Kurscodes der Mitglieder)
  gehört der Suite und ist in `acds-lib` kompiliert; der Code eines Kurses muss
  das Präfix von acpc tragen (AOP).
- `--catalogue DIR` liest ein Verzeichnis, das wie `specs/catalogs` aufgebaut ist, statt
  der eingebauten Kopie (einen Checkout, während an ihm geschrieben wird).
- **Die Prüfung** prüft den Katalog gegen sich selbst und gegen die Flotte. Eine
  Voraussetzung oder ein Kurs, der einem anderen Mitglied gehört (AO101 von actr), wird im
  Katalog dieses Mitglieds in der Flotte nachgeschlagen — in den Checkouts mit `--fleet-root`,
  sonst in der Installation (`$AO_HOME/<member>/specs/catalogs`).
- **Die Bewertung** (Labs, praktische Aufgaben, Prüfungsbögen) gehört der Suite: Ein Prüfkommando
  läuft über `sh -c` mit gesetztem `LAB`, das gewählte aoex zuerst im PATH, und
  besteht bei seinem erwarteten Exit-Status und seiner erwarteten Ausgabe. Ein Bogen wird mit einem Seed aus den Pools gezogen und trägt nie die Antworten; ein Blatt wird gegen den Bogen bewertet, den seine Prüfung und sein Seed nennen.
- **Das Zertifikatsregister** ist eine Datei, `certificates.json` in
  `$AO_DATA/acpc/register`; acpc schreibt es, die Suite liest es für den Lernnachweis
  und die Partnerstufe. Sein Format und seine Zustände gehören der Suite
  (`acds/lib/src/register.rs`, `badge.rs`).
- Keine Familie hängt zur Laufzeit von acpc ab; acpc liest die Dokumente der Familien
  und die Spezifikationen ihrer CLI-Oberfläche als Daten.

## Diagramme

- Jedes Bild unten wird von `aoex diag` aus einer Quelle erzeugt, die AO hält — nie von Hand gezeichnet; `aoex diag export --docs` auf dieser Seite zeichnet sie neu, und die Flotten-Prüfung check-doc-diagrams schlägt bei einem veralteten Bild fehl.
- Die Begriffe: Ein DAG (gerichteter azyklischer Graph) hat Pfeile in eine Richtung und keinen Pfad, der zurückkommt — eine Karte, eine Build-Reihenfolge, eine Kette; ein DG (gerichteter Graph) darf einen haben — die Bedarfe der Familien, ein Netzwerk, ein Zustandsautomat.

- Als UML-Komponente: was es nutzt, wer es nutzt, die Daemons, die es ausliefert.

<!-- diag:view uml_component_acpc -->
![UML: acpc — Komponenten](../diagrams/types/uml_component_acpc.svg)
