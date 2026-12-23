---
lesson: ao223-modes
title: "Full, delta and synthetic — and when to synthesize"
---

# Full, delta and synthetic — and when to synthesize

The video script of lesson ao223-modes (course AO223). The facts are those of
pkmg/docs/md/commands.md and pkmg/specs/run/wf/base/synthesize.yaml. Each scene's `visual` block is what the video build draws; the
`at` numbers are the narration's sentences, counted from 1.

## 1. slide: Three kinds of package

**Shows:** The title "Full, delta, synthetic" and a chain of packages: full, delta, delta, synthetic full.

**Narration:** A chain holds packages of three kinds: a full package, delta packages, and the synthetic full. This lesson explains each, and when to make a synthetic one.

```visual
layout: title
title: "Full, delta, synthetic"
blocks:
- {type: lead, text: "the packages of a chain", at: 1}
- {type: pills, items: ["full", "delta", "synthetic full"], at: 2}
```

## 2. slide: Full and delta

**Shows:** --mode full starts a chain; --mode delta extends one and never creates it.

**Narration:** With mode full, a pack writes a complete package and starts a chain. With mode delta it writes only what changed since the last package. A delta always extends an existing chain; it never creates one, so a delta without a full refuses to run.

```visual
blocks:
- type: columns
  columns:
  - {head: "--mode full", lines: ["a complete package", "starts a chain"], at: 1}
  - {head: "--mode delta", lines: ["what changed", "extends a chain — never creates one"], at: 2}
```

## 3. slide: The synthetic full

**Shows:** Deltas merged into a new full package without reading the source again.

**Narration:** A long row of deltas makes a restore slower. A synthetic full merges them into a new full package from the chain itself, without reading the source again. The chain gets a new anchor, and later deltas build on it.

```visual
blocks:
- {type: statement, text: "A synthetic full is made from the chain — not from the source.", at: 1}
```

## 4. slide: When to synthesize

**Shows:** The criteria — overwrite percent, deltas since the anchor — and --synthesize-when check | due | force.

**Narration:** Two criteria say when a synthetic full is due: how much of the data the deltas have overwritten, as a percentage, and how many deltas there are since the anchor. synthesize-when check only reports whether it is due; due synthesizes when a criterion is met; force synthesizes at once.

```visual
blocks:
- type: table
  head: ["--synthesize-when", "does"]
  rows:
  - {cells: ["check", "reports whether it is due"], at: 1}
  - {cells: ["due", "synthesizes when a criterion is met"], at: 2}
  - {cells: ["force", "synthesizes now"], at: 3}
- {type: note, text: "criteria: overwrite percent · deltas since the anchor", at: 4}
```

## 5. slide: What to remember

**Shows:** Three lines.

**Narration:** To remember: full starts a chain, delta extends it. A synthetic full is made from the chain. And check, due and force say when.

```visual
blocks:
- type: bullets
  items:
  - {text: "full starts — delta extends", at: 2}
  - {text: "synthetic: from the chain", at: 3}
  - {text: "check · due · force", at: 4}
```
