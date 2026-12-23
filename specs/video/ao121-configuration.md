---
lesson: ao121-configuration
title: "The Configuration window"
---

# The Configuration window

The video script of lesson ao121-configuration (course AO121). The facts are those of
fgui/README.md and ao/docs/md/configuration.md §2. Each scene's `visual` block is what the video build draws; the
`at` numbers are the narration's sentences, counted from 1.

## 1. slide: Every setting in one place

**Shows:** The title "Configuration" and twelve groups.

**Narration:** The Configuration window shows every setting of the families, in twelve groups. For each setting you see its value, where the value comes from, and its scope.

```visual
layout: title
title: "Configuration"
blocks:
- {type: lead, text: "every setting — its value, source and scope", at: 1}
- {type: pills, items: ["12 groups"], at: 2}
```

## 2. slide: Global, product, own

**Shows:** Three levels: a global value, a product's value, the family's own value; and a FORCED global value.

**Narration:** A value can be set at three levels: global for every family, for a product, or for the family itself. The most specific value is used. A global value marked forced cannot be overridden below it. And a value set at a lower level can be reset, so that the inherited one applies again.

```visual
blocks:
- type: table
  head: ["level", "applies to"]
  rows:
  - {cells: ["global", "every family"], at: 1}
  - {cells: ["product", "the families of a product"], at: 2}
  - {cells: ["own", "this family"], at: 3}
- {type: note, text: "FORCED global: not overridden below · reset: the inherited value again", at: 4}
```

## 3. term: The same on the command line

**Shows:** A terminal: `aoex cfgs list keys --family prot`.

**Narration:** The same settings are on the command line. aoex cfgs list keys lists a family's keys.

```visual
commands:
- run: aoex cfgs list keys --family prot
  at: 2
note: "the keys of prot"
```

## 4. slide: What to remember

**Shows:** Three lines.

**Narration:** To remember: twelve groups, each setting with its value, source and scope. Global, product and own values, the most specific wins. And a forced global value cannot be overridden.

```visual
blocks:
- type: bullets
  items:
  - {text: "value · source · scope", at: 2}
  - {text: "global → product → own", at: 3}
  - {text: "FORCED is not overridden", at: 4}
```
