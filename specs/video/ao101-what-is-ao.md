---
lesson: ao101-what-is-ao
title: "AO in ten minutes"
---

# AO in ten minutes

The video script of lesson ao101-what-is-ao (course AO101). The facts are those of
ao/README.md and ao/docs/md/overview.md. Each scene's `visual` block is what the video build draws; the
`at` numbers are the narration's sentences, counted from 1.

## 1. slide: What AO does

**Shows:** The title "AO" and the line "discover · migrate · protect · transfer · control the processing".

**Narration:** Welcome to AO. In two sentences: AO discovers an estate, migrates it, and protects it. It transfers files under governance, and it controls and observes the processing that runs on them. Everything you will see in this course comes back to these few activities, and to one way of calling them.

```visual
layout: title
title: "AO"
blocks:
- {type: lead, text: "an asset-lifecycle platform, driven from one CLI or one GUI", at: 1}
- {type: pills, items: ["discover", "migrate", "protect", "transfer", "control"], at: 2}
- {type: note, text: "one estate · one way of working", at: 3}
```

## 2. slide: The primary applications

**Shows:** Five applications in a row — protect, migrate, workflow, managed file transfer, discover — and observability as a layer above them.

**Narration:** AO has five primary applications. Protect backs up, restores, archives and recovers. Migrate moves systems and data from one product to another. Workflow runs the processing of the estate. Managed file transfer moves files under governance. Discover finds what the estate holds. Observability layers on top of them, with insight specific to each product.

```visual
blocks:
- {type: pills, items: [protect, migrate, workflow, "managed file transfer", discover], at: 1}
- {type: layers, rows: [{label: observability, items: ["product-specific insight"], at: 7}, {label: applications, items: [protect, migrate, workflow, mftr, discover], at: 2}, {label: substrates, items: ["the mechanisms they compose"], at: 7}]}
```

## 3. slide: One way of calling everything

**Shows:** The pattern `aoex <family> <activity> --parameter value`, and beside it the GUI's command form with the same parameters.

**Narration:** Everything in AO is called the same way. On the command line it is aoex, the family, the activity, and its parameters. In the self-service GUI it is the same command as a form, with the same parameters. There are no wizards, job types or extra configuration objects: an activity is made concrete by its parameters, nothing else.

```visual
blocks:
- {type: code, lines: [{text: "aoex <family> <activity> --parameter value …", at: 1}]}
- type: columns
  columns:
  - {head: "command line", lines: ["aoex prot backup --source … --target …"], at: 2}
  - {head: "GUI", lines: ["the same command as a form", "the same parameters"], at: 2}
- {type: statement, text: "An activity is made concrete by its parameters — nothing else.", at: 3}
```

## 4. term: The families on this host

**Shows:** A terminal: `aoex prvd list` and `aoex stnd list --jurisdiction eu --tag backup`, two families answering in the same shape.

**Narration:** Here is the shape on a real host. Every family answers in the same form: a family name, an activity, its parameters. The providers family lists the outside systems it knows; the standards family lists the backup requirements of the European rules. Different families, the same way of asking.

```visual
commands:
- run: aoex prvd list
  at: 2
- run: aoex stnd list --jurisdiction eu --tag backup
  at: 3
note: "two families, one shape: aoex <family> <activity> --parameters"
```

## 5. slide: What to remember

**Shows:** Three lines: "discover, migrate, protect, transfer, control"; "five applications, observability on top"; "aoex <family> <activity> — or the same form in the GUI".

**Narration:** Three things to remember. AO covers the lifecycle of an estate: discover, migrate, protect, transfer and control its processing. Five applications do the work, observability sits on top. And everything is called the same way, on the command line or in the GUI. Next: how the families are classified.

```visual
blocks:
- type: bullets
  items:
  - {text: "discover · migrate · protect · transfer · control", at: 2}
  - {text: "five applications — observability on top", at: 3}
  - {text: "aoex <family> <activity> — or the same form in the GUI", at: 4}
```
