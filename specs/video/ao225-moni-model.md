---
lesson: ao225-moni-model
title: "Checks, health states and problems"
---

# Checks, health states and problems

The video script of lesson ao225-moni-model (course AO225). The facts are those of
moni/README.md §The model and moni/docs/md/processing.md. Each scene's `visual` block is what the video build draws; the
`at` numbers are the narration's sentences, counted from 1.

## 1. slide: The monitoring model

**Shows:** The title "Checks, health, problems" and three pills.

**Narration:** Monitoring in AO rests on three ideas: checks, health states and problems.

```visual
layout: title
title: "The monitoring model"
blocks:
- {type: lead, text: "checks → health → problems", at: 1}
- {type: pills, items: ["checks", "health", "problems"], at: 2}
```

## 2. slide: Checks and health

**Shows:** A check against a threshold on the current reading; the health state per asset; availability and SLA.

**Narration:** A check compares the current reading of a value with its thresholds. The results of an asset's checks give its health state. Over time, the health states give availability, and availability is measured against an SLA.

```visual
blocks:
- type: pills
  items: ["a reading", "→ a check against thresholds", "→ the asset's health", "→ availability against the SLA"]
  at: 1
```

## 3. slide: The problem lifecycle

**Shows:** Five steps: open, notify, acknowledge, escalate, resolve.

**Narration:** When a check fails, a problem opens. It is notified to the people responsible. Someone acknowledges it. If nobody does in time, it escalates. And when the reading is good again, it is resolved.

```visual
blocks:
- {type: pills, items: [open, notify, acknowledge, escalate, resolve], at: 1}
```

## 4. term: On the command line

**Shows:** A terminal: `aoex moni daemon list`.

**Narration:** On the command line, aoex moni daemon list shows the daemons moni watches on this host.

```visual
commands:
- run: aoex moni daemon list
  at: 2
note: "the daemons moni watches"
```

## 5. slide: What to remember

**Shows:** Three lines.

**Narration:** To remember: checks read values against thresholds, and give each asset its health. Health gives availability against the SLA. And a problem runs from open to resolved.

```visual
blocks:
- type: bullets
  items:
  - {text: "checks → health → availability", at: 2}
  - {text: "open · notify · acknowledge · escalate · resolve", at: 3}
```
