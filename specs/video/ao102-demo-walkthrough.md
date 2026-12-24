---
lesson: ao102-demo-walkthrough
title: "The volume demo — backup, five changes, delta, restore, verify"
---

# The volume demo — backup, five changes, delta, restore, verify

The video script of lesson ao102-demo-walkthrough (course AO102). The facts are those of
prot/docs/md/demo-ba-re-vf.md and prot/specs/example/wf/demo-ba-re-vf-1.yaml. Each scene's `visual` block is what the video build draws; the
`at` numbers are the narration's sentences, counted from 1.

## 1. slide: A demo that proves itself

**Shows:** The title "The volume demo" and the line "backup, five changes, delta, restore, verify — each step proven".

**Narration:** The volume demo is the shortest way to see Protect prove what it did. It backs up a test tree, changes it in five recorded ways, backs up the delta, proves the delta found exactly those changes, restores the result and verifies it. Every step is a run you can open.

```visual
layout: title
title: "The volume demo"
blocks:
- {type: lead, text: "backup · five changes · delta · restore · verify", at: 1}
- {type: pills, items: ["demo-ba-re-vf-1"], at: 2}
- {type: note, text: "every step a run you can open", at: 3}
```

## 2. slide: The steps in order

**Shows:** A numbered list: housekeeping, test data, a fresh chain, backup full, five changes, backup delta, the delta proved, restore, verify, the report.

**Narration:** The steps run in order. Housekeeping clears what an earlier run left. The test-data tool builds a tree. A fresh chain is started and the tree is backed up full. Then five recorded changes: modify, add, delete, rename and attributes. A delta backup follows, and the demo proves that the delta recorded exactly the five changes. Finally it restores, verifies, and writes a report.

```visual
blocks:
- type: table
  head: ["#", step]
  rows:
  - {cells: ["1", "housekeeping"], at: 2}
  - {cells: ["2", "test data"], at: 3}
  - {cells: ["3", "a fresh chain, backup full"], at: 4}
  - {cells: ["4", "five changes: modify · add · delete · rename · attributes"], at: 5}
  - {cells: ["5", "backup delta — the delta proved against the changes"], at: 6}
  - {cells: ["6", "restore · verify · the report"], at: 7}
```

## 3. slide: Child runs

**Shows:** The demo's run with its child runs listed under it, one per family step.

**Narration:** Each family step of the demo runs as a child run of the demo's own run. In the runs window they are listed under the demo's row: backup full, the changes, backup delta, the delta check, restore and verify. A child run has its own id, journal and output, so you can open the one that interests you, or the one that failed.

```visual
blocks:
- type: columns
  columns:
  - {head: "the demo's run", lines: ["demo-ba-re-vf-1"], at: 1}
  - {head: "its child runs", lines: ["backup-full", "the five changes", "backup-delta", "the-delta-matches", "restore · verify-restore"], at: 2}
- {type: note, text: "each with its own id, journal and output", at: 3}
```

## 4. slide: Why one gigabyte is enough

**Shows:** A tree of many small and large files, links and attributes, under the line "variety, not volume".

**Narration:** The demo runs at one gigabyte, and that is enough. What a backup must get right is not volume but variety: small and large files, deep directories, links, attributes and renames. The test tree has all of them, and the five changes touch each kind. A larger size only takes longer; it does not test more.

```visual
blocks:
- {type: statement, text: "Variety, not volume, decides what a backup must get right.", at: 1}
- {type: note, text: "small and large files · depth · links · attributes · renames", at: 2}
```

## 5. term: The chain on the command line

**Shows:** A terminal: `aoex pkmg check chain` on the demo's chain, printing its state.

**Narration:** After the demo you can look at its chain yourself. aoex pkmg check chain reads the chain without changing it and tells you its state: a chain, with its packages, ready to restore.

```visual
commands:
- run: aoex pkmg check chain --source $AO_DATA/prot/example/chains/demo-ba-re-vf-1/chain
  at: 2
note: "the demo's chain, read without a change"
```

## 6. slide: What to remember

**Shows:** Three lines: "the demo proves each step"; "every step is a child run"; "variety, not volume".

**Narration:** To remember: the demo proves each of its steps, the delta against the recorded changes and the restore against the source. Every step is a child run you can open. And variety, not volume, is what a backup test needs. In the operator course you run this demo yourself.

```visual
blocks:
- type: bullets
  items:
  - {text: "the demo proves each step", at: 2}
  - {text: "every step is a child run", at: 3}
  - {text: "variety, not volume", at: 4}
```
