---
lesson: ao103-migrate
title: "Migrate — any-to-any, by pair and phase"
---

# Migrate — any-to-any, by pair and phase

The video script of lesson ao103-migrate (course AO103). The facts are those of
migr/README.md and trfm/README.md. Each scene's `visual` block is what the video build draws; the
`at` numbers are the narration's sentences, counted from 1.

## 1. slide: Any to any

**Shows:** The title "Migrate" and the line "by pair and by phase".

**Narration:** Migrate moves a system or its data from one product to another. It works by pair and by phase: a pair from the catalogue says what goes from where to where, and the phases say how the move is cut into steps.

```visual
layout: title
title: "Migrate"
blocks:
- {type: lead, text: "any to any — by pair and by phase", at: 1}
- {type: pills, items: ["pair", "phase"], at: 2}
```

## 2. slide: Pairs and phases

**Shows:** A pair (source product → target product) and three phases in a row: initial, delta, cutover.

**Narration:** A migration pair names a source and a target from the catalogue. The move then runs in phases. The initial phase copies the bulk while the source keeps working. Delta phases bring over what changed since. The cutover is the short last step, when the source stops and the target takes over.

```visual
blocks:
- {type: code, lines: [{text: "source product → target product", at: 1}]}
- {type: pills, items: [initial, delta, cutover], at: 2}
- type: table
  head: [phase, does]
  rows:
  - {cells: [initial, "the bulk, while the source works"], at: 3}
  - {cells: [delta, "what changed since"], at: 4}
  - {cells: [cutover, "the source stops, the target takes over"], at: 5}
```

## 3. slide: Data and systems

**Shows:** Two paths: data movement as pack then unpack; system migration as extract, transform, emit.

**Narration:** Pure data movement is composed from the pack substrate: pack on the source side, unpack on the target. A system migration adds three steps: extract the definitions from the source, transform them, and emit them into the target. The same families serve every pair.

```visual
blocks:
- type: columns
  columns:
  - {head: "data", lines: ["pack → unpack"], at: 1}
  - {head: "systems", lines: ["extract → transform → emit"], at: 2}
```

## 4. slide: What trfm does

**Shows:** A source tool's definition lifted into an intermediate representation, and lowered into another tool's form.

**Narration:** The transform family is the heart of a system migration. It lifts a tool's definition, for example a job scheduler's, into an intermediate representation, and lowers that into another tool's form. Because every tool meets in the middle, a new source or target is one lifter or lowerer, not one converter per pair.

```visual
blocks:
- type: pills
  items: ["source definition", "→ intermediate representation", "→ target definition"]
  at: 1
- {type: statement, text: "Lift once, lower anywhere.", at: 3}
```

## 5. term: The catalogue

**Shows:** A terminal: `aoex migr catalog list`.

**Narration:** The catalogue of pairs is on the command line. aoex migr catalog list shows the pairs this installation knows.

```visual
commands:
- run: aoex migr catalog list
  at: 2
note: "the migration pairs"
```

## 6. slide: What to remember

**Shows:** Three lines: "a pair and its phases"; "data: pack and unpack — systems: extract, transform, emit"; "trfm lifts and lowers".

**Narration:** To remember: a migration is a pair and its phases — initial, delta, cutover. Data moves by pack and unpack; systems by extract, transform and emit. And trfm lifts a definition into one representation and lowers it into another.

```visual
blocks:
- type: bullets
  items:
  - {text: "a pair · initial, delta, cutover", at: 2}
  - {text: "data: pack → unpack — systems: extract → transform → emit", at: 3}
  - {text: "trfm lifts and lowers", at: 4}
```
