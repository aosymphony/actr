---
lesson: ao121-runs-table
title: "The runs table — history, child runs, output, acts"
---

# The runs table — history, child runs, output, acts

The video script of lesson ao121-runs-table (course AO121). The facts are those of
guip/docs/md/processing.md §3 and wfen/docs/md/processing.md §2. Each scene's `visual` block is what the video build draws; the
`at` numbers are the narration's sentences, counted from 1.

## 1. slide: Everything that runs

**Shows:** The title "The runs table" and a row with elapsed, cpu, max RSS and status.

**Narration:** The runs table shows everything the workflow engine ran, runs, or holds. Each run is one row: how long it took, the processor time it used, the most memory it held, and its status. Open a row and you see its live output.

```visual
layout: title
title: "The runs table"
blocks:
- {type: lead, text: "history · child runs · output · acts", at: 1}
- {type: pills, items: ["elapsed", "cpu", "max RSS", "status"], at: 2}
```

## 2. slide: Child runs

**Shows:** A run's row with its child runs listed under it; each with its own id, journal and record.

**Narration:** A workflow that calls another workflow starts a child run. The child is listed under its parent's row, with its own id, its own journal and its own record. So you find the step that failed by opening the run, then its child.

```visual
blocks:
- type: columns
  columns:
  - {head: "a run", lines: ["its row"], at: 1}
  - {head: "its child runs", lines: ["listed under it", "own id · journal · record"], at: 2}
```

## 3. slide: The acts

**Shows:** A pull-down on a run's row: rerun from a step, skip, force OK, hold, release.

**Narration:** Each run has acts in a pull-down. Rerun from a step starts again where you choose. Skip passes over a step not started yet. Force OK marks a failed step as done. Hold keeps a run from starting, and release lets it go.

```visual
blocks:
- type: table
  head: ["act", "does"]
  rows:
  - {cells: ["rerun from a step", "starts again where you choose"], at: 1}
  - {cells: ["skip", "passes a step not started yet"], at: 2}
  - {cells: ["force OK", "marks a failed step done"], at: 3}
  - {cells: ["hold · release", "keeps a run waiting · lets it go"], at: 4}
```

## 4. slide: What to remember

**Shows:** Three lines.

**Narration:** To remember: one row per run, with its time, processor, memory and status. Child runs sit under their parent. And the acts let you rerun, skip, force, hold and release.

```visual
blocks:
- type: bullets
  items:
  - {text: "one row per run", at: 2}
  - {text: "child runs under their parent", at: 3}
  - {text: "rerun · skip · force OK · hold · release", at: 4}
```
