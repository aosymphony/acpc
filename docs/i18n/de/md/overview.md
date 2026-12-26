---
kind: overview
translated_from: {source: md/overview.md, sha256: 20735fdd72c7941c780a3f075724629af140c74a4e8d05dfd11649403f8fda41, lang: de}
---

# AO Academy, Partnerzertifizierung — Übersicht

*Was acpc hält, für wen es gedacht ist und wo es in der Akademie-Suite steht.*

**Die Partnerzertifizierung von AO, als Daten: worin sich die Mitarbeiter eines Partners zertifizieren, wie die Prüfung gezogen und bewertet wird und was eine Partnerorganisation nach ihren zertifizierten Mitarbeitern ist.** acpc — die Partnerzertifizierung von AO Academy, ein Mitglied der Lern-Suite [acds](../../../acds/README.md) — hält drei Zertifizierungen nach Niveau (AOCP-OPR Operator, AOCP-ADM Administrator, AOCP-ADV Advanced), jede mit den Kursen dahinter, was zuerst gehalten werden muss, wie lange ein Zertifikat gilt und wie es erneuert wird; eine Prüfung pro Zertifizierung — einen schriftlichen Bogen, mit einem Seed aus Fragenpools gezogen und gegen eine Bestehensgrenze bewertet, und praktische Aufgaben, bewertet von einem `aoex`-Kommando; die Partnerstufen nach zertifizierten Mitarbeitern (die zertifizierte Stufe übernimmt den First-Level-Support ihrer Kunden); und den Partnerkurs für den First-Level-Support AOP121.

## In der Suite

AO Academy ist eine Suite aus drei Mitgliedern — actr (Kundenschulung), acpc
(Partnerzertifizierung), acse (Sales Enablement, intern) — und der Suite
selbst, acds, die hält, was sie teilen: das Vokabular, die Lernpfade
über die Mitglieder hinweg, das Katalogformat und seine Prüfung, den Lab-Bewerter,
die Prüfungsbögen, den Video-Workflow. `aoex acds list catalogues`
zeigt die Kurse aller Mitglieder zusammen; `aoex acds list paths` die Wege
durch sie.

## Was es hält

| | wo | was |
|---|---|---|
| Zertifizierungen und Stufen | `specs/catalogs/certification/certifications.yaml` | die Partnerstufen (die zertifizierten Mitarbeiter, die jede braucht, First-Level-Support) und die Zertifizierungen (Niveau, Kurse, Anforderungen, Prüfung, Gültigkeit, Rezertifizierung) |
| Prüfungen | `specs/catalogs/certification/exams/<exam>.yaml` | der schriftliche Teil (Fragenpools mit ihren Antworten und Quellen, die Ziehungen, die Zeit, die Bestehensgrenze) und die praktischen Aufgaben mit ihren Prüfungen |
| Partnerkurs | `specs/catalogs/curriculum/courses/AOP121.yaml` | First-Level-Support: den Fall eines Kunden aufnehmen, seine Belege lesen, ihn lösen oder eskalieren |
| Zertifikatsregister | `$AO_DATA/acpc/register` | wer welche Zertifizierung hält, seit wann und bis wann; die Partnerstufe wird daraus berechnet |
| wie es funktioniert | [docs/md/certification.md](certification.md) | die Zertifizierungen, die Prüfungen, die Stufen |
| Kurskatalog | [docs/md/curriculum.md](curriculum.md) | erzeugt von `acds/scripts/gen-curriculum.py --member acpc` |

## Die Regeln hinter dem Material

1. **Nie eine Funktion erfinden.** Eine Lektion lehrt, was laut den Dokumenten der Familie
   gebaut ist; eine Lücke ist eine geplante Lektion.
2. **Jedes Lab wird von einem Kommando bewertet, das existiert** — geprüft gegen die
   Spezifikation der CLI-Oberfläche der Familie.
3. **Jede Aussage und jede Antwort nennt das Dokument, auf dem sie beruht.**
4. **Nur der aktuelle Stand.** Das Material beschreibt AO, wie es ist.
