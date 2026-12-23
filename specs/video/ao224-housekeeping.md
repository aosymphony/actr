---
lesson: ao224-housekeeping
title: "Housekeeping — plan, execute, prune"
---

# Housekeeping — plan, execute, prune

The video script of lesson ao224-housekeeping (course AO224). The facts are those of
prot/docs/md/commands.md §housekeeping and §archive. Each scene's `visual` block is what the video build draws; the
`at` numbers are the narration's sentences, counted from 1.

## 1. slide: Retention in three steps

**Shows:** The title "Housekeeping" and three steps: plan, execute, prune.

**Narration:** Housekeeping removes what retention no longer needs, in three steps: plan, execute and prune. Each step can be checked before the next.

```visual
layout: title
title: "Housekeeping"
blocks:
- {type: lead, text: "plan → execute → prune", at: 1}
- {type: pills, items: ["plan", "execute", "prune"], at: 2}
```

## 2. slide: Plan

**Shows:** A read-only plan built by an age-based retention rule, written to a file for review.

**Narration:** The plan comes first. It applies an age-based retention rule to a chain and lists what would go and what stays. It is read-only and written to a file, so someone can review it.

```visual
blocks:
- {type: statement, text: "The plan is read-only — and reviewable.", at: 1}
```

## 3. slide: Execute, then prune

**Shows:** Execute: logical-delete markers, idempotent. Prune: after the grace period, irreversible, confirmed.

**Narration:** Executing the plan sets logical-delete markers. It is idempotent: running it twice changes nothing more. Nothing is gone yet. Only prune, after the grace period, removes the data — irreversibly, and only when confirmed.

```visual
blocks:
- type: table
  head: ["step", "does", "can be undone"]
  rows:
  - {cells: ["plan", "lists what would go", "nothing changes"], at: 1}
  - {cells: ["execute", "sets logical-delete markers", "yes, within the grace period"], at: 2}
  - {cells: ["prune", "removes, after the grace period", "no — confirmed first"], at: 3}
```

## 4. slide: A legal hold wins

**Shows:** A held package kept, and the packages it reads from kept with it.

**Narration:** A legal hold overrides retention. A held package is kept, and so are the packages it reads from, because a delta cannot be restored without the packages beneath it.

```visual
blocks:
- {type: statement, text: "A hold keeps the package — and everything it reads from.", at: 1}
```

## 5. slide: What to remember

**Shows:** Three lines.

**Narration:** To remember: plan, execute, prune — only prune is final. Execute is idempotent. And a legal hold keeps a package and what it depends on.

```visual
blocks:
- type: bullets
  items:
  - {text: "plan · execute · prune — only prune is final", at: 2}
  - {text: "execute is idempotent", at: 3}
  - {text: "a hold keeps what a package reads from", at: 4}
```
