---
lesson: ao101-editions
title: "Editions — Community, Standard, Professional, Enterprise"
---

# Editions — Community, Standard, Professional, Enterprise

The video script of lesson ao101-editions (course AO101). The facts are those of
ao/docs/md/editions.md §1, the wfen and wlen READMEs. Each scene's `visual` block is what the video build draws; the
`at` numbers are the narration's sentences, counted from 1.

## 1. slide: One codebase

**Shows:** The title "Editions" and the line "an edition is a bundle of entitlements over one codebase".

**Narration:** AO has editions, but it has one codebase. An edition is a named bundle of entitlements over that codebase. There is no separate build per edition: the same programs run, and the licence says what they may do.

```visual
layout: title
title: "Editions — Community, Standard, Professional, Enterprise"
blocks:
- {type: lead, text: "a bundle of entitlements over one codebase", at: 1}
- {type: pills, items: ["Community", "Standard", "Professional", "Enterprise"], at: 2}
- {type: note, text: "no build per edition", at: 3}
```

## 2. slide: Community is open source

**Shows:** Community on the left: open source, one node, free; the paid editions on the right, each holding everything of the one below.

**Narration:** Community is the open-source edition. It runs on one node and it is free. Standard, Professional and Enterprise are the closed-source editions, and each holds everything of the one below it. An add-on is the closed part of an open family: the same commands, and more of them.

```visual
blocks:
- type: columns
  columns:
  - {head: "Community", lines: ["open source", "one node", "free"], at: 1}
  - {head: "Standard · Professional · Enterprise", lines: ["closed source", "each holds the one below", "add-ons: the closed part of an open family"], at: 2}
```

## 3. slide: Three axes

**Shows:** Three arrows: scale, breadth, governance.

**Narration:** The editions grow along three axes. Scale: how many nodes work together and how big the estate may get. Breadth: which products and functions are entitled. Governance: what a whole company needs to control who does what. Where a function is the same, the editions differ only in how big the estate may get.

```visual
blocks:
- type: table
  head: ["axis", "what grows"]
  rows:
  - {cells: ["scale", "nodes working together, the size of the estate"], at: 1}
  - {cells: ["breadth", "the products and functions entitled"], at: 2}
  - {cells: ["governance", "control of who does what, company-wide"], at: 3}
```

## 4. slide: The engines' two modes

**Shows:** wfen and wlen, each with a tiny mode (open source, one node, capped) and an enterprise mode.

**Narration:** The two engines show the idea. The workflow engine and the workload engine each have a tiny mode: open source, one node, with caps. That is community software, and it is enough to learn and to run a small estate. The enterprise modes add several nodes, clustering and the full set of scheduler objects.

```visual
blocks:
- type: columns
  columns:
  - {head: "tiny mode", lines: ["open source", "one node", "capped"], at: 1}
  - {head: "enterprise mode", lines: ["several nodes", "a cluster", "the full scheduler objects"], at: 2}
- {type: note, text: "wfen and wlen alike", at: 3}
```

## 5. slide: What to remember

**Shows:** Three lines: "one codebase, entitlements per edition"; "Community: open source, one node, free"; "scale, breadth, governance".

**Narration:** To remember: one codebase, and the edition decides the entitlements. Community is open source, on one node, for free. And the paid editions add scale, breadth and governance. Next: the GUI.

```visual
blocks:
- type: bullets
  items:
  - {text: "one codebase — the edition decides the entitlements", at: 2}
  - {text: "Community: open source, one node, free", at: 3}
  - {text: "paid editions add scale, breadth, governance", at: 4}
```
