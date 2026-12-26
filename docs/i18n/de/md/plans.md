---
kind: reference
topic: plans
translated_from: {source: md/plans.md, sha256: 82ab2bcaed3a03767971c262a3377fac54741ffbd3136ff51f49f5adc3f69cf0, lang: de}
---

# ACTR-Pläne

*Was die Kundenschulung der AO Academy ausführen wird, und wann — so, wie die Workflow-Engine es plant. ACTR liefert keinen eigenen Plan und kein eigenes Projekt; ihre geplanten Kommandos stehen im Plan der Engine neben denen jeder anderen Familie ([`wfen/docs/md/plans.md`](../../../wfen/docs/md/plans.md)).*

## Der Plan

- `aoex wfen plan`, was ein geplanter Lauf zeigt, und die Fenster „Plans“: [der Plan](../../../ao/docs/md/plans.md#the-plan).

## Projekte und manuelle Arbeit

- Eine Schulungs- oder Zertifizierungskampagne ist ein **Projekt** der Engine: eine oder mehrere Familien, ein Start, ein Ende und ihre Meilensteine (`aoex wfen define project`).
- Ein Schritt, den eine Person tut — das Lab eines Lernenden, die Abnahme durch einen Trainer — ist ein `work:`-Schritt einer Karte, geplant in `ao-proj` ([`proj/docs/md/commands.md`](../../../../cl/proj/docs/md/commands.md)).
- Die Karten von ACTR haben keinen `work:`-Schritt: Ihre Kommandos laufen unbeaufsichtigt.
