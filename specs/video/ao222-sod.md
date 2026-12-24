---
lesson: ao222-sod
title: "Segregation of duties — conflicts, four eyes, recertification"
---

# Segregation of duties — conflicts, four eyes, recertification

The video script of lesson ao222-sod (course AO222). The facts are those of
usrm/README.md §Segregation of duties. Each scene's `visual` block is what the video build draws; the
`at` numbers are the narration's sentences, counted from 1.

## 1. slide: No one does it all alone

**Shows:** The title "Segregation of duties" and three pills: conflicts, four eyes, recertification.

**Narration:** Segregation of duties makes sure that no one person can do a sensitive thing alone. AO does it in three ways: conflicting duties, the four-eyes approval, and the regular recertification of accounts.

```visual
layout: title
title: "Segregation of duties"
blocks:
- {type: lead, text: "no one does it all alone", at: 1}
- {type: pills, items: ["conflicts", "four eyes", "recertification"], at: 2}
```

## 2. slide: Conflicting duties

**Shows:** The roles file with two duties marked as conflicting; an account holding both refused.

**Narration:** The roles file names duties that conflict, for example requesting a deletion and approving it. An account that would hold both is refused, and so is a command that needs both from the same person.

```visual
blocks:
- {type: statement, text: "Conflicting duties are named in the roles file — and refused together.", at: 1}
```

## 3. slide: Four eyes

**Shows:** A request by one account, a grant by another, the run with --approval; self-approval refused.

**Narration:** A command that needs approval is first requested, with a reason. A second account that holds the approve right grants it. Only then does the command run, with the approval named. Nobody can approve their own request.

```visual
blocks:
- type: pills
  items: ["request", "→ grant by another account", "→ the run with --approval"]
  at: 2
- {type: statement, text: "No self-approval.", at: 4}
```

## 4. slide: Recertification and check modes

**Shows:** A review of accounts with a recorded decision; the modes off, warn (default) and enforce.

**Narration:** From time to time an administrator reviews the accounts and records a recertification decision for each. On the command line the duty check runs in one of three modes: off, warn, which is the default, or enforce.

```visual
blocks:
- type: table
  head: ["mode", "the duty check"]
  rows:
  - {cells: ["off", "does not run"], at: 1}
  - {cells: ["warn", "warns — the default"], at: 2}
  - {cells: ["enforce", "refuses"], at: 3}
- {type: note, text: "recertification: review the accounts, record a decision", at: 4}
```

## 5. slide: What to remember

**Shows:** Three lines.

**Narration:** To remember: conflicting duties are refused together. Approvals take a second account, never your own. And accounts are recertified, with a recorded decision.

```visual
blocks:
- type: bullets
  items:
  - {text: "conflicts refused together", at: 2}
  - {text: "four eyes — no self-approval", at: 3}
  - {text: "recertify the accounts", at: 4}
  - {text: "off · warn · enforce", at: 5}
```
