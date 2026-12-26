---
translated_from: {source: ../README.md, sha256: 948cdf39ed278ac7debe0e40ad5ffe1a1f4060e41b41239a21f32011b865096b, lang: de}
---

# actr — AO Academy, die AO-Kurse

**Die AO-Kurse, als Daten: was zu lernen ist, auf welchem Niveau, aus welchen Dokumenten und wie ein Lab bewertet wird.** actr — die Kurse von AO Academy, ein Mitglied der Lern-Suite [acds](../acds/README.md) — ist der Ort, an dem Partner, die AO verkaufen, lernen, AO zu installieren, zu betreiben und zu betreuen; es hält die Kurse von der Einführung bis zum Fortgeschrittenen mit Codes im Stil von Red Hat (AO101 … AO324): Module und Lektionen (Video, Lab, Quiz, Lektüre), jede Lektion mit ihren Lernzielen, den Familien, die sie behandelt, und den Dokumenten, aus denen sie gebaut ist; jedes Lab wird von einem `aoex`-Kommando bewertet, das existiert; die Videoskripte seiner Videolektionen.

> **Produkt · Mitglied von acds · Schulung** · Oberflächen: **CLI** (`aoex-actr`) + **Bibliothek** (`actr-lib`)

AO Academy ist das Angebot an Partner, die AO verkaufen wollen: Sie lernen hier, AO zu verkaufen,
zu installieren und zu betreuen, und in [acpc](../acpc/README.md), wo sie
zertifiziert werden. Eine Kundenakademie, die die eigenen Betreiber eines Kunden schult, ist
nicht gebaut: Eine eigene Familie (lern) würde diese Kurse für
Kunden übernehmen; bis dahin schult ein zertifizierter Partner sie mit diesen Kursen.

Das Material handelt von den Familien und ist aus ihren Dokumenten gebaut; die
Dokumente bleiben in ihren Familien. Das Format, die Prüfung und die Darstellungen der Kommandos
gehören der Suite (`acds-lib`); das Vokabular — Niveaus, Zweige,
Zielgruppen — gehört der Suite und ist mit ihr eingebaut.

## Was darin ist

| | wo | was |
|---|---|---|
| Curriculum | `specs/catalogs/curriculum/courses/AO*.yaml` | eine Datei pro Kurs: Module → Lektionen mit Lernzielen, Familien, Voraussetzungen, Quellen, Dauer und Aufbau, Aufgaben und Prüfung eines Labs oder den Fragen eines Quiz |
| Videoskripte | `specs/video/<lesson>.md` | Sprechertext und Szenen (slide, diagram, gui, term), jede mit dem Bild, das der Build zeichnet |
| Kurskatalog | [docs/md/curriculum.md](docs/md/curriculum.md) | erzeugt von `acds/scripts/gen-curriculum.py --member actr` |
| Ergebnisbeispiel | `specs/example/wf/actr-customer-training.yaml` | das Material der Kundenschulung als Dokumente: zwei Kursgliederungen (AO101, AO124), ein Lab-Blatt, der Szenenplan einer Videolektion, nach `$AO_DATA/actr/example/customer-training` — die Ergebnisse des Laufs (Results → Outputs) |

## Das Kommando

| Kommando | was es tut |
|---|---|
| `aoex actr list curricula [--level L] [--track T] [--audience A] [--lessons true]` | die Kurse nach Niveau — Code, Zweig, Lektionen, Zeit, Titel, Zielgruppe; `--lessons` listet die Lektionen |
| `aoex actr show curriculum <id>` | einen Kurs (seine Gliederung), ein Modul oder eine Lektion vollständig: Lernziele, Familien, Voraussetzungen, Quellen, das Lab oder das Quiz |
| `aoex actr outline curriculum <course> [--out FILE]` | einen Kurs als Dokument (Markdown): seine Module und Lektionen mit Lernzielen, Familien und Quellen, Aufbau, Aufgaben und Prüfung jedes Labs, die Fragen jedes Quiz — nie eine Antwort; geschrieben nach `--out`, sonst ausgegeben |
| `aoex actr show lab <lab>` | ein Lab: sein Aufbau, seine Aufgaben und die Prüfung, die es bewertet |
| `aoex actr check lab <lab> [--lab-dir DIR] [--aoex PATH] [--dry-run true]` | ein Lab BEWERTEN: sein Prüfkommando läuft mit `LAB` auf das Lab-Verzeichnis gesetzt (Vorgabe `$AO_DATA/actr/labs/<lab>`), das angegebene aoex zuerst im PATH; bestanden endet mit 0, nicht bestanden mit 1 |
| `aoex actr video plan <lesson>` | den Szenenplan des Skripts einer Videolektion (`specs/video/<lesson>.md`): Art jeder Szene, was sie zeigt, ihr Sprechertext, ihre Länge |
| `aoex actr build video <lesson> \| --all-pilot true [--scenes N,…]` | das Video: MP4 (ein Kapitel pro Szene), SRT und Titelbild nach `$AO_DATA/actr/video/<lesson>/`, über die Pipeline der Suite (Werkzeuge: `$AO_HOME/config/acds/video.toml`) |
| `aoex actr check [--fleet-root DIR]` | DIE PRÜFUNG: der Katalog gegen sich selbst und gegen die Flotte (die Checkouts mit `--fleet-root`, sonst `$AO_HOME`); Fehler enden mit 1 |
| `aoex actr set \| get policy` | die Parameter-Richtlinien der Flotte (clap) |

Jedes Kommando nimmt `--output text|json`; `--catalogue DIR`
(`AO_ACTR_CATALOGUE`) liest eine andere Kopie des Katalogs als die
eingebaute. Einzelheiten: [docs/md/commands.md](docs/md/commands.md).

## Abhängigkeiten / Abhängige

- **rust-dependencies**: acds (`acds-lib`, `acds-embed`: das Format, die
  Prüfung, die Darstellungen, die Einbettung), clap (`command-spec`: der gemeinsame
  Parser, die Parameter-Richtlinie).
- **rust-dependents**: keine.

- **wf-dependencies / wf-dependents**: keine. Der Katalog verweist als Daten auf die
  Dokumente und die Spezifikationen der CLI-Oberfläche der Familien.

## Status

Gebaut: 17 Kurse (AO101 … AO324, 136 Lektionen; 5 geplant, wo die Funktion eine dokumentierte Lücke ist), ihre Labs mit Prüfungen und Quizzen, drei Pilot-Videoskripte (ao101-principle, ao102-prot-intro, ao102-chains-and-packages); `actr-lib`, `aoex actr`, Man-Pages, das Dokument-Kommando (`outline curriculum`) und seine Ergebnisse, das Beispiel `actr-customer-training`; die Spezifikation der CLI-Oberfläche, atomare Karten und zwei CLI-Szenarien. **Noch nicht:** die Skripte der anderen Videolektionen. Anleitungen: [Übersicht](docs/md/overview.md) ·
[Architektur](docs/md/architecture.md) · [Kommandos](docs/md/commands.md) ·
[Konfiguration](docs/md/configs.md) · [Curriculum](docs/md/curriculum.md) ·
der [Autorenleitfaden](../acds/docs/md/authoring-guide.md) der Suite.
