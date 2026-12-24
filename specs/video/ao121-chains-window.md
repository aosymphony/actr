---
lesson: ao121-chains-window
title: "Chains, packages and parquet in the GUI"
---

# Chains, packages and parquet in the GUI

The video script of lesson ao121-chains-window (course AO121). The facts are those of
fgui/docs/md/processing.md §5. Each scene's `visual` block is what the video build draws; the
`at` numbers are the narration's sentences, counted from 1.

## 1. slide: Chains are found, not declared

**Shows:** The title "Chains in the GUI" and the line "the daemon scans its chain roots".

**Narration:** In the GUI you never declare a chain. The daemon scans its chain roots and lists every chain it finds there. A backup that writes a new chain under a root makes it appear.

```visual
layout: title
title: "Chains in the GUI"
blocks:
- {type: lead, text: "discovered, not declared", at: 1}
- {type: pills, items: ["chain roots"], at: 2}
- {type: note, text: "the daemon scans them", at: 3}
```

## 2. slide: Chain, package, contents

**Shows:** Three levels: a chain, its packages, what a package holds.

**Narration:** Open a chain and you see its packages in order: the full one first, then the deltas. Open a package and you see what it holds: its containers, its metadata and its crawl files.

```visual
blocks:
- type: columns
  columns:
  - {head: "a chain", lines: ["its packages in order"], at: 1}
  - {head: "a package", lines: ["containers", "metadata", "crawl files"], at: 2}
```

## 3. slide: The Parquet window

**Shows:** A parquet file's footer (schema, row groups) and its rows.

**Narration:** A package's crawl files are Parquet. The Parquet window reads one: its footer first, with the schema and the row groups, then its rows. It is how you see what a backup recorded about each file.

```visual
blocks:
- {type: statement, text: "The footer first — then the rows.", at: 1}
- {type: note, text: "what a backup recorded about each file", at: 2}
```

## 4. slide: What to remember

**Shows:** Three lines.

**Narration:** To remember: chains are discovered under the chain roots. A chain holds packages, a package holds its contents. And the Parquet window shows a crawl file's footer and rows.

```visual
blocks:
- type: bullets
  items:
  - {text: "chains are discovered", at: 2}
  - {text: "chain → packages → contents", at: 3}
  - {text: "Parquet: the footer, then the rows", at: 4}
```
