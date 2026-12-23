---
lesson: ao103-discover
title: "Discover — read-only discovery of an estate"
---

# Discover — read-only discovery of an estate

The video script of lesson ao103-discover (course AO103). The facts are those of
disc/README.md and crwl/README.md. Each scene's `visual` block is what the video build draws; the
`at` numbers are the narration's sentences, counted from 1.

## 1. slide: Discover reads, never writes

**Shows:** The title "Discover" and the line "read-only discovery into the AO asset model".

**Narration:** Discover finds out what an estate holds, and it does so read-only: it never changes the systems it looks at. What it finds it emits as assets into the canonical AO asset model, the one register the other products read.

```visual
layout: title
title: "Discover"
blocks:
- {type: lead, text: "read-only discovery of an estate", at: 1}
- {type: pills, items: ["read-only", "the AO asset model"], at: 2}
- {type: note, text: "nothing in the estate is changed", at: 3}
```

## 2. slide: Three layers

**Shows:** Three layers: infrastructure, application, data — with examples: storage and VMs, databases and schedulers, files and their metadata.

**Narration:** Discovery is layered. The infrastructure layer finds hosts, virtual machines and storage. The application layer finds databases, schedulers and backup products. The data layer finds files and their metadata. Each layer emits its assets into the same model, so a file can be traced to the volume and the host it lives on.

```visual
blocks:
- type: layers
  rows:
  - {label: data, items: [files, metadata], at: 4}
  - {label: application, items: [databases, schedulers, "backup products"], at: 3}
  - {label: infrastructure, items: [hosts, "virtual machines", storage], at: 2}
```

## 3. slide: Two ways it runs

**Shows:** Two columns: per-product discoverers, and the HTTP-discoverer registry dispatched by `aoex disc discover`.

**Narration:** It runs in two ways. Per-product discoverers are code written for a product or system. The HTTP-discoverer registry describes many more systems as data, and aoex disc discover dispatches to them. Both end in the same asset model.

```visual
blocks:
- type: columns
  columns:
  - {head: "per-product discoverers", lines: ["code per product or system"], at: 1}
  - {head: "the HTTP-discoverer registry", lines: ["systems described as data", "dispatched by aoex disc discover"], at: 2}
- {type: note, text: "both emit into the same asset model", at: 3}
```

## 4. slide: Discover is not the crawler

**Shows:** Two families side by side: disc (discovery) and crwl (the filesystem walkers), with arrows from crwl to both pack and disc.

**Narration:** Do not confuse discovery with the crawlers. The crawl family provides the filesystem walkers. The pack substrate uses them to know what to pack, and discovery uses them to know what a filesystem holds. Discovery is a product; the walkers are a substrate built into both.

```visual
blocks:
- type: columns
  columns:
  - {head: "disc", lines: ["a product", "finds assets, read-only"], at: 1}
  - {head: "crwl", lines: ["a substrate", "the filesystem walkers", "used by pack and by disc"], at: 2}
```

## 5. term: Discovery on this host

**Shows:** A terminal: `aoex disc layer list` and `aoex disc engine list`.

**Narration:** On the command line, the discover family shows its layers and its engines. These are reads: they list what discovery can do on this host, and change nothing.

```visual
commands:
- run: aoex disc layer list
  at: 2
- run: aoex disc engine list
  at: 3
note: "layers and engines, read only"
```

## 6. slide: What to remember

**Shows:** Three lines: "read-only"; "infrastructure, application, data"; "disc finds, crwl walks".

**Narration:** To remember: discovery is read-only and fills the one asset model. It is layered: infrastructure, application, data. And disc finds assets, while crwl provides the walkers that pack and discovery share.

```visual
blocks:
- type: bullets
  items:
  - {text: "read-only — into one asset model", at: 2}
  - {text: "infrastructure · application · data", at: 3}
  - {text: "disc finds — crwl walks", at: 4}
```
