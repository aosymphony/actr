---
kind: architecture
translated_from: {source: md/architecture.md, sha256: 76e7dafecde06bbb3e7800f2d5fb59f671facb49e2e3a716281921d582022054, lang: de}
---

# AO Academy, Kundenschulung — Architektur

*Wie actr gebaut ist: sein Katalog in seine Bibliothek kompiliert, Format, Prüfung und Darstellungen der Suite.*

| Teil | was es ist |
|---|---|
| `specs/catalogs/` | der Katalog — die Daten, die das Produkt sind |
| `actr-lib` (`lib/`) | der Katalog, von seinem Build-Skript eingebaut (`acds-embed`), gelesen mit dem Vokabular der Suite (`acds_lib::Catalogue::member`) |
| `aoex-actr` (`cli/`) | das Kommando: sein eigener clap-Baum; was es ausgibt, sind die Darstellungen der Suite (`acds_lib::render`) |

- Das Vokabular (Niveaus, Zweige, Zielgruppen, die Präfixe der Kurscodes der Mitglieder)
  gehört der Suite und ist in `acds-lib` kompiliert; der Code eines Kurses muss
  das Präfix von actr tragen (AO).
- `--catalogue DIR` liest ein Verzeichnis, das wie `specs/catalogs` aufgebaut ist, statt
  der eingebauten Kopie (einen Checkout, während an ihm geschrieben wird).
- **Die Prüfung** prüft den Katalog gegen sich selbst und gegen die Flotte. Eine
  Voraussetzung oder ein Kurs, der einem anderen Mitglied gehört (AO101 von actr), wird im
  Katalog dieses Mitglieds in der Flotte nachgeschlagen — in den Checkouts mit `--fleet-root`,
  sonst in der Installation (`$AO_HOME/<member>/specs/catalogs`).
- **Vorbereiten und Beweisen** (Labs) gehört der Suite: `setup lab` bereitet das Verzeichnis
  eines Labs vor, zuerst die Labs, auf denen es aufbaut; `test lab` führt Vorbereitung, Prüfung,
  Lösung und noch einmal die Prüfung in einem frischen Verzeichnis aus.
- **Die Bewertung** (Labs, Quizze) gehört der Suite: Ein Prüfkommando
  läuft über `sh -c` mit gesetztem `LAB`, das gewählte aoex zuerst im PATH, und
  besteht bei seinem erwarteten Exit-Status und seiner erwarteten Ausgabe.
- **Videos** werden vom Video-Workflow der Suite (piper, Playwright, ffmpeg) nach `$AO_DATA/actr/video/<lesson>/` gebaut.
- Keine Familie hängt zur Laufzeit von actr ab; actr liest die Dokumente der Familien
  und die Spezifikationen ihrer CLI-Oberfläche als Daten.

## Diagramme

- Jedes Bild unten wird von `aoex diag` aus einer Quelle erzeugt, die AO hält — nie von Hand gezeichnet; `aoex diag export --docs` auf dieser Seite zeichnet sie neu, und die Flotten-Prüfung check-doc-diagrams schlägt bei einem veralteten Bild fehl.
- Die Begriffe: Ein DAG (gerichteter azyklischer Graph) hat Pfeile in eine Richtung und keinen Pfad, der zurückkommt — eine Karte, eine Build-Reihenfolge, eine Kette; ein DG (gerichteter Graph) darf einen haben — die Bedarfe der Familien, ein Netzwerk, ein Zustandsautomat.

- Als UML-Komponente: was es nutzt, wer es nutzt, die Daemons, die es ausliefert.

<!-- diag:view uml_component_actr -->
![UML: actr — Komponenten](../diagrams/types/uml_component_actr.svg)
