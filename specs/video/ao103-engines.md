---
lesson: ao103-engines
title: "The two engines — workflow (wfen) and workload (wlen)"
---

# The two engines — workflow (wfen) and workload (wlen)

The video script of lesson ao103-engines (course AO103). The facts are those of
wfen/README.md and wlen/README.md. Each scene's `visual` block is what the video build draws; the
`at` numbers are the narration's sentences, counted from 1.

## 1. slide: Two engines, two questions

**Shows:** The title "The two engines" and two questions: "what runs, in which order?" and "where does it run, with what?".

**Narration:** AO has two engines, and each answers one question. The workflow engine, wfen, decides what runs and in which order. The workload engine, wlen, decides where a unit of work runs and with what resources.

```visual
layout: title
title: "The two engines"
blocks:
- {type: lead, text: "what runs and in which order — where it runs and with what", at: 1}
- {type: pills, items: ["wfen", "wlen"], at: 2}
```

## 2. slide: The split

**Shows:** Two columns: wfen — steps, order, calendars, conditions; wlen — nodes, cores, memory, queues.

**Narration:** The workflow engine reads a card: its steps, their order, the conditions and the calendar. When a step is due, the workload engine places it: on which node, with how many cores and how much memory, in which queue. The workflow never needs to know the machines, and the machines never need to know the workflow.

```visual
blocks:
- type: columns
  columns:
  - {head: "wfen — what and when", lines: ["steps and their order", "conditions", "calendars"], at: 1}
  - {head: "wlen — where and with what", lines: ["nodes", "cores and memory", "queues"], at: 2}
```

## 3. slide: Runners hand work to wlen

**Shows:** A step with `runner: ssh | slurm | htcondor`, an arrow to wlen, and wlen placing it on that backend.

**Narration:** A step names its runner. A shell step runs locally. A step with runner ssh, slurm or htcondor is handed to the workload engine, which places it on that backend. So a workflow can drive a remote host or a compute cluster without a second scheduler.

```visual
blocks:
- {type: code, lines: [{text: "runner: ssh | slurm | htcondor", at: 2}]}
- type: pills
  items: ["wfen: the step is due", "→ wlen", "→ the backend"]
  at: 2
- {type: note, text: "a remote host or a compute cluster — no second scheduler", at: 3}
```

## 4. slide: Two modes each

**Shows:** A table: tiny — open source, one node, capped; enterprise — several nodes, clustering.

**Narration:** Each engine has two modes. The tiny mode is open source, runs on one node and is capped. It is the community edition, enough to learn and for a small estate. The enterprise mode runs on several nodes and adds clustering.

```visual
blocks:
- type: table
  head: ["mode", "wfen and wlen"]
  rows:
  - {cells: ["tiny", "open source · one node · capped"], at: 1}
  - {cells: ["enterprise", "several nodes · clustering"], at: 2}
```

## 5. term: The engines on this host

**Shows:** A terminal: `aoex wfen schedule list` and `aoex wfen queue list`.

**Narration:** On the command line you can ask the workflow engine what is scheduled and what waits in its queues. Both are reads.

```visual
commands:
- run: aoex wfen schedule list
  at: 2
- run: aoex wfen queue list
  at: 3
note: "what is scheduled, what waits"
```

## 6. slide: What to remember

**Shows:** Three lines: "wfen: what and when"; "wlen: where and with what"; "tiny and enterprise modes".

**Narration:** To remember: the workflow engine decides what runs and when; the workload engine decides where and with what. A step's runner hands it to the workload engine. And both have a tiny, open-source mode and an enterprise mode.

```visual
blocks:
- type: bullets
  items:
  - {text: "wfen: what runs, in which order", at: 2}
  - {text: "wlen: where it runs, with what", at: 3}
  - {text: "tiny and enterprise modes", at: 4}
```
