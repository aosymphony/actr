---
lesson: ao101-taxonomy
title: "Products, suites and substrates"
---

# Products, suites and substrates

The video script of lesson ao101-taxonomy (course AO101). The facts are those of
ao/docs/md/substrates-and-products.md and ao/REPOS.toml. Each scene's `visual` block is what the video build draws; the
`at` numbers are the narration's sentences, counted from 1.

## 1. slide: A fleet of families

**Shows:** The title "Products, suites and substrates" and the line "every family is one of five classes".

**Narration:** AO ships as a fleet of families: one family, one repository. Every family has one class, and the class tells you how to read it. There are five: a product, a suite, a substrate, commons and a utility. Once you can read the class, you know whether you buy it, use it, or find it inside something else.

```visual
layout: title
title: "Products, suites and substrates"
blocks:
- {type: lead, text: "every family is one of five classes", at: 1}
- {type: pills, items: ["product", "suite", "substrate", "commons", "utility"], at: 2}
```

## 2. slide: The five classes

**Shows:** A table: product — adopted for its own sake; suite — a collection of products, nothing of its own; substrate — built into others; commons — code the families share; utility — used directly by a person.

**Narration:** A product is adopted for its own sake: protect, migrate, the workflow engine. A suite is a collection of products; its commands are its members' commands, and it keeps no records of its own. A substrate is built into others and never adopted for itself. Commons is the code the families share: it is compiled into them, and nobody installs it. A utility is used directly by a person, and no other family needs it to run.

```visual
blocks:
- type: table
  head: ["class", "what it is", "for example"]
  rows:
  - {cells: ["product", "adopted for its own sake", "prot · migr · wfen"], at: 1}
  - {cells: ["suite", "a collection of products, nothing of its own", "eams · icts · acds"], at: 2}
  - {cells: ["substrate", "built into others", "pkgm · crwl · cfgs"], at: 3}
  - {cells: ["commons", "code the families share, compiled in", "base · fndn · lang"], at: 4}
  - {cells: ["utility", "used directly by a person", "parq · util · stnd"], at: 5}
```

## 3. slide: Six kinds of substrate

**Shows:** Six cards: library, service, operation, model, platform, tool — each with one example.

**Narration:** Substrates come in six kinds. A library is code linked into other families. A service runs beside them. An operation belongs to one family, like the chain operations of the pack substrate. A model is a shared vocabulary or data model. A platform carries the others. And a tool serves the people who build and run the fleet.

```visual
blocks:
- type: cards
  columns: 3
  cards:
  - {head: library, body: "code linked in", at: 2}
  - {head: service, body: "runs beside", at: 3}
  - {head: operation, body: "an operation of one family", at: 4}
  - {head: model, body: "a shared vocabulary", at: 5}
  - {head: platform, body: "carries the others", at: 6}
  - {head: tool, body: "for the fleet's people", at: 7}
```

## 4. slide: Reading a classification line

**Shows:** The phrase "substrate · operation of pkgm" split into its parts: class, kind, owner.

**Narration:** Every family states its class in one line at the top of its README. Read it left to right. "Product · application" is something you adopt. "Substrate · operation of pkgm" is a substrate of the kind operation, owned by the pack family. "Suite, learning" is an umbrella of learning products. The same line is recorded in the fleet register and checked by the release gate.

```visual
blocks:
- {type: code, lines: [{text: "substrate · operation of pkgm", at: 1}]}
- type: table
  head: [part, means]
  rows:
  - {cells: [substrate, "the class"], at: 3}
  - {cells: [operation, "the kind"], at: 3}
  - {cells: ["of pkgm", "the family it belongs to"], at: 3}
- {type: note, text: "recorded in REPOS.toml · checked by the release gate", at: 5}
```

## 5. slide: What to remember

**Shows:** Three lines: "five classes"; "six substrate kinds"; "the classification line tells you how to read a family".

**Narration:** To remember: five classes — product, suite, substrate, commons, utility. Six kinds of substrate. And the classification line at the top of every README tells you how to read the family. Next: the editions.

```visual
blocks:
- type: bullets
  items:
  - {text: "five classes: product · suite · substrate · commons · utility", at: 2}
  - {text: "six substrate kinds", at: 3}
  - {text: "the classification line says how to read a family", at: 4}
```
