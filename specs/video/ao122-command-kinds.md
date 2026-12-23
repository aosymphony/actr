---
lesson: ao122-command-kinds
title: "Atomic, compound and complex commands"
---

# Atomic, compound and complex commands

The video script of lesson ao122-command-kinds (course AO122). The facts are those of
ao/docs/md/single-source-verb-workflows.md §5a and ao/docs/md/steps.md. Each scene's `visual` block is what the video build draws; the
`at` numbers are the narration's sentences, counted from 1.

## 1. slide: Three kinds of command

**Shows:** The title "Command kinds" and three pills: atomic, compound, complex.

**Narration:** AO commands come in three kinds: atomic, compound and complex. They look the same when you call them; they differ in what is behind them.

```visual
layout: title
title: "Command kinds"
blocks:
- {type: lead, text: "atomic · compound · complex", at: 1}
- {type: pills, items: ["atomic", "compound", "complex"], at: 2}
```

## 2. slide: The three kinds

**Shows:** A table: atomic — one compiled command of one family; compound — a command of commands; complex — a preset of a compound.

**Narration:** An atomic command is a compiled command of one family: its card has one step, the command itself. A compound command is a command of commands: its card's steps call atomic or other compound commands. A complex command is a preset of a compound, with some parameters fixed.

```visual
blocks:
- type: table
  head: ["kind", "is"]
  rows:
  - {cells: ["atomic", "one compiled command, one step"], at: 1}
  - {cells: ["compound", "a card whose steps call commands"], at: 2}
  - {cells: ["complex", "a compound with fixed parameters"], at: 3}
```

## 3. slide: Every command runs under the engines

**Shows:** Any command, an arrow to the workflow engine, and its work placed by the workload engine.

**Narration:** Whatever its kind, every command runs under the workflow engine, and its work is placed by the workload engine. That is why even a single atomic command can be held, resumed, limited in time and memory, and found again in the runs table.

```visual
blocks:
- {type: statement, text: "Every command: run by the workflow engine, placed by the workload engine.", at: 1}
```

## 4. slide: What to remember

**Shows:** Three lines.

**Narration:** To remember: atomic is one compiled command, compound is a command of commands, complex is a preset. And every command runs under the two engines.

```visual
blocks:
- type: bullets
  items:
  - {text: "atomic: one compiled command", at: 2}
  - {text: "compound: a command of commands", at: 3}
  - {text: "complex: a preset of a compound", at: 4}
  - {text: "all run under the engines", at: 5}
```
