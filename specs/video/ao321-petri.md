---
lesson: ao321-petri
title: "Petri nets — places, tokens, inhibitor and read arcs"
---

# Petri nets — places, tokens, inhibitor and read arcs

The video script of lesson ao321-petri (course AO321). The facts are those of
the wfen Petri-net series and wfen/docs/md/processing.md §4. Each scene's `visual` block is what the video build draws; the
`at` numbers are the narration's sentences, counted from 1.

## 1. slide: Beyond the DAG

**Shows:** The title "Petri nets" and the line "cycles, waits for messages, resources".

**Narration:** Most workflow engines run a directed acyclic graph: steps, and arrows between them, never back. The enterprise workflow engine can also run Petri nets, which express what a DAG cannot.

```visual
layout: title
title: "Petri nets"
blocks:
- {type: lead, text: "what a DAG cannot express", at: 1}
- {type: pills, items: ["cycles", "waits for messages", "resources"], at: 2}
```

## 2. slide: Places, transitions, tokens

**Shows:** A small net: places holding tokens, transitions that fire when their input places hold tokens.

**Narration:** A Petri net has places and transitions. Places hold tokens. A transition fires when each of its input places holds a token; it takes them and puts tokens into its output places. A token can be work, a message, or a free resource.

```visual
blocks:
- type: bullets
  items:
  - {text: "places hold tokens", at: 1}
  - {text: "a transition fires when its inputs hold tokens", at: 2}
  - {text: "tokens: work · messages · resources", at: 3}
```

## 3. slide: Inhibitor and read arcs

**Shows:** An inhibitor arc (fires only when a place is empty) and a read arc (needs a token without taking it).

**Narration:** Two kinds of arc add precision. An inhibitor arc lets a transition fire only while a place is empty, for example while no maintenance is running. A read arc needs a token without consuming it, like a permission that stays in place.

```visual
blocks:
- type: columns
  columns:
  - {head: "inhibitor arc", lines: ["fires only while the place is empty"], at: 1}
  - {head: "read arc", lines: ["needs a token, does not take it"], at: 2}
```

## 4. slide: Why it matters

**Shows:** A cycle that waits for a message and shares a limited resource — impossible as a DAG.

**Narration:** With these, a workflow can loop until a condition holds, wait for a message from outside, and share a limited resource between branches. On the scheduler's own objects, that is a feature the compared workflow engines do not have.

```visual
blocks:
- {type: statement, text: "Loops, waits and shared resources — on the scheduler's own objects.", at: 1}
```

## 5. slide: What to remember

**Shows:** Three lines.

**Narration:** To remember: places, transitions and tokens. Inhibitor arcs wait for empty places, read arcs need tokens without taking them. And a Petri net expresses cycles, waits and resources that a DAG cannot.

```visual
blocks:
- type: bullets
  items:
  - {text: "places · transitions · tokens", at: 2}
  - {text: "inhibitor and read arcs", at: 3}
  - {text: "cycles, waits, resources", at: 4}
```
