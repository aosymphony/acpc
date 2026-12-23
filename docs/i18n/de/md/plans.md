---
kind: reference
topic: plans
translated_from: {source: md/plans.md, sha256: 4d956934fe10f712e8cb2aab172792c36455ba11b9f363056adec7d5097598af, lang: de}
---

# ACPC-Pläne

*Was die Partnerzertifizierung der AO Academy ausführen wird, und wann — so, wie die Workflow-Engine es plant. ACPC liefert keinen eigenen Plan und kein eigenes Projekt; ihre geplanten Kommandos stehen im Plan der Engine neben denen jeder anderen Familie ([`wfen/docs/md/plans.md`](../../../wfen/docs/md/plans.md)).*

## Der Plan

- `aoex wfen plan`, was ein geplanter Lauf zeigt, und die Fenster „Plans“: [der Plan](../../../ao/docs/md/plans.md#the-plan).

## Projekte und manuelle Arbeit

- Eine Schulungs- oder Zertifizierungskampagne ist ein **Projekt** der Engine: eine oder mehrere Familien, ein Start, ein Ende und ihre Meilensteine (`aoex wfen define project`).
- Ein Schritt, den eine Person tut — das Lab eines Lernenden, die Abnahme durch einen Trainer — ist ein `work:`-Schritt einer Karte, geplant in `ao-proj` ([`proj/docs/md/commands.md`](../../../../cl/proj/docs/md/commands.md)).
- Die Karten von ACPC haben keinen `work:`-Schritt: Ihre Kommandos laufen unbeaufsichtigt.

## Zertifizierungspläne sind Dokumente

- `aoex acpc certification plan <certification|tier>` schreibt den **Zertifizierungsplan** eines Lernenden oder eines Partners (Markdown): die Kurse in Reihenfolge, die Teile der Prüfung, die Gültigkeit und die Erneuerung.
- Er ist ein Ergebnis eines Laufs ([`results.md`](results.md)), kein Engine-Plan.
