---
lesson: ao323-four-verbs
title: "discover → extract → transform → emit"
---

# discover → extract → transform → emit

The video script of lesson ao323-four-verbs (course AO323). The facts are those of
migr/docs/md/four-verb-workflow.md §1 and §2. Each scene's `visual` block is what the video build draws; the
`at` numbers are the narration's sentences, counted from 1.

## 1. slide: Four verbs, one pipe

**Shows:** The title "Four verbs" and disc, extr, trfm, emit in a row.

**Narration:** Every migration in AO runs as a sequence of four kinds of verb: discover, extract, transform and emit. They compose like a Unix pipe.

```visual
layout: title
title: "Four verbs"
blocks:
- {type: lead, text: "discover → extract → transform → emit", at: 1}
- {type: pills, items: ["disc", "extr", "trfm", "emit"], at: 2}
```

## 2. slide: Producers and the IO subsystem

**Shows:** Three producers (disc, extr, trfm) and emit as the IO subsystem — the only verb that writes.

**Narration:** Discover, extract and transform are producers: each reads its input and produces bytes, and none of them writes anywhere. Emit is the IO subsystem. It writes a producer's output to its destination, and it is the only verb that changes state. So there is one place to audit every write.

```visual
blocks:
- type: columns
  columns:
  - {head: "producers", lines: ["disc · extr · trfm", "read, produce, never write"], at: 1}
  - {head: "emit", lines: ["the IO subsystem", "the only verb that writes"], at: 2}
- {type: note, text: "one place to audit every write", at: 3}
```

## 3. slide: Four steps or six

**Shows:** Data categories: disc, emit, extr, emit. Structure categories: disc, emit, extr, emit, trfm, emit.

**Narration:** A data category, such as a filesystem, runs four steps: discover, emit, extract, emit. A structure category, such as workflows, adds a transform and its emit, six steps in all. Each emit is also a gate where governance can stop the move.

```visual
blocks:
- {type: code, lines: [{text: "data:       disc │ emit │ extr │ emit", at: 1}, {text: "structure:  disc │ emit │ extr │ emit │ trfm │ emit", at: 2}]}
- {type: note, text: "each emit: a gate", at: 3}
```

## 4. slide: What to remember

**Shows:** Three lines.

**Narration:** To remember: four verbs compose like a pipe. Only emit writes. And data categories take four steps, structure categories six.

```visual
blocks:
- type: bullets
  items:
  - {text: "disc · extr · trfm · emit", at: 2}
  - {text: "only emit writes", at: 3}
  - {text: "data: 4 steps — structure: 6", at: 4}
```
