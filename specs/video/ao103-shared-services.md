---
lesson: ao103-shared-services
title: "Accounts, configuration, providers, standards, documentation"
---

# Accounts, configuration, providers, standards, documentation

The video script of lesson ao103-shared-services (course AO103). The facts are those of
the usrm, cfgs, prvd, stnd and docs READMEs. Each scene's `visual` block is what the video build draws; the
`at` numbers are the narration's sentences, counted from 1.

## 1. slide: What every family shares

**Shows:** The title "Shared services" and five pills: usrm, cfgs, prvd, stnd, docs.

**Narration:** Every AO family stands on the same shared services. Five matter from the first day: accounts, configuration, providers, standards and documentation. Each is a family of its own, and each works the same way for every product.

```visual
layout: title
title: "Shared services"
blocks:
- {type: lead, text: "what every family stands on", at: 1}
- {type: pills, items: ["usrm", "cfgs", "prvd", "stnd", "docs"], at: 2}
```

## 2. slide: Accounts

**Shows:** The user family: users with roles, MFA, service accounts, sessions — and segregation of duties.

**Narration:** The user family is the account plane. Users have roles; a role is a set of permissions. Logins use two factors. Service accounts run unattended work. Sessions end everywhere at logout. And segregation of duties keeps conflicting rights apart, with a second person's approval where a rule asks for one.

```visual
blocks:
- type: bullets
  items:
  - {text: "users and roles", at: 2}
  - {text: "two factors", at: 3}
  - {text: "service accounts and sessions", at: 4}
  - {text: "segregation of duties — four eyes", at: 5}
```

## 3. slide: Configuration and providers

**Shows:** Two columns: cfgs — every setting by the same rules, GUI and CLI; prvd — one outside system declared beside the code.

**Narration:** The configuration family holds every family's settings, and changes them by the same rules in the GUI and on the command line. The providers family declares each outside system once, beside the code of the family that serves it, so a connection is described in one place.

```visual
blocks:
- type: columns
  columns:
  - {head: "cfgs", lines: ["every family's settings", "the same rules in GUI and CLI"], at: 1}
  - {head: "prvd", lines: ["outside systems", "declared once, beside the code"], at: 2}
```

## 4. slide: Standards and documentation

**Shows:** Two columns: stnd — the catalogue of standards, referenced by requirement id; docs — the documentation tooling.

**Narration:** The standards family is a catalogue of rules and standards, for example the European operational-resilience rules. Families reference a requirement by its id, so a feature can say which requirement it serves. The docs family is the tooling that turns every family's documents into readable and printable form.

```visual
blocks:
- type: columns
  columns:
  - {head: "stnd", lines: ["a catalogue of standards", "referenced by requirement id"], at: 1}
  - {head: "docs", lines: ["the documentation tooling"], at: 2}
```

## 5. term: Reading them

**Shows:** A terminal: `aoex usrm role list` and `aoex stnd list --jurisdiction eu --tag backup`.

**Narration:** Two reads on the command line: the roles of the user family, and the backup requirements in the standards catalogue.

```visual
commands:
- run: aoex usrm role list
  at: 2
- run: aoex stnd list --jurisdiction eu --tag backup
  at: 3
note: "roles · standards"
```

## 6. slide: What to remember

**Shows:** Five lines, one per family.

**Narration:** To remember: usrm for accounts and roles, cfgs for settings, prvd for outside systems, stnd for standards, docs for documents. Every product uses them the same way.

```visual
blocks:
- type: bullets
  items:
  - {text: "usrm — accounts, roles, four eyes", at: 2}
  - {text: "cfgs — settings", at: 3}
  - {text: "prvd — outside systems", at: 4}
  - {text: "stnd — standards", at: 5}
  - {text: "docs — documents", at: 6}
```
