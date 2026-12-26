---
kind: overview
translated_from: {source: md/overview.md, sha256: d285ceffc0a3594072bbcbee8cd4e1cceeef7c31358fb4f0b377c3a3177f9e26, lang: de}
---

# AO Academy, Kundenschulung — Übersicht

*Was actr hält, für wen es gedacht ist und wo es in der Akademie-Suite steht.*

**Die Kundenkurse von AO, als Daten: was zu lernen ist, auf welchem Niveau, aus welchen Dokumenten und wie ein Lab bewertet wird.** actr — die Kundenschulung von AO Academy, ein Mitglied der Lern-Suite [acds](../../../acds/README.md) — hält die Kurse von der Einführung bis zum Fortgeschrittenen mit Codes im Stil von Red Hat (AO101 … AO324): Module und Lektionen (Video, Lab, Quiz, Lektüre), jede Lektion mit ihren Lernzielen, den Familien, die sie behandelt, und den Dokumenten, aus denen sie gebaut ist; jedes Lab wird von einem `aoex`-Kommando bewertet, das existiert; die Videoskripte seiner Videolektionen.

## In der Suite

AO Academy ist eine Suite aus drei Mitgliedern — actr (Kundenschulung), acpc
(Partnerzertifizierung), acse (Sales Enablement, intern) — und der Suite
selbst, acds, die hält, was sie teilen: das Vokabular, die Lernpfade
über die Mitglieder hinweg, das Katalogformat und seine Prüfung, den Lab-Bewerter,
die Prüfungsbögen, den Lernnachweis, den Video-Workflow. `aoex acds list catalogues`
zeigt die Kurse aller Mitglieder zusammen; `aoex acds list paths` die Wege
durch sie.

## Was es hält

| | wo | was |
|---|---|---|
| Curriculum | `specs/catalogs/curriculum/courses/AO*.yaml` | eine Datei pro Kurs: Module → Lektionen mit Lernzielen, Familien, Voraussetzungen, Quellen, Dauer und Aufbau, Aufgaben und Prüfung eines Labs oder den Fragen eines Quiz |
| Videoskripte | `specs/video/<lesson>.md` | Sprechertext und Szenen (slide, diagram, gui, term), jede mit dem Bild, das der Build zeichnet |
| Kurskatalog | [docs/md/curriculum.md](curriculum.md) | erzeugt von `acds/scripts/gen-curriculum.py --member actr` |

## Die Regeln hinter dem Material

1. **Nie eine Funktion erfinden.** Eine Lektion lehrt, was laut den Dokumenten der Familie
   gebaut ist; eine Lücke ist eine geplante Lektion.
2. **Jedes Lab wird von einem Kommando bewertet, das existiert** — geprüft gegen die
   Spezifikation der CLI-Oberfläche der Familie.
3. **Jede Aussage und jede Antwort nennt das Dokument, auf dem sie beruht.**
4. **Nur der aktuelle Stand.** Das Material beschreibt AO, wie es ist.
