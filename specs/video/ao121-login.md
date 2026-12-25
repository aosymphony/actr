---
lesson: ao121-login
title: "Logging in — the layered login and the account icon"
---

# Logging in — the layered login and the account icon

The video script of lesson ao121-login (course AO121). The facts are those of
fgui/README.md and fgui/docs/md/processing.md §7. Each scene's `visual` block is what the video build draws; the
`at` numbers are the narration's sentences, counted from 1.

## 1. slide: One login, three layers

**Shows:** The title "Logging in" and three layers: the host, a family, an area.

**Narration:** Logging in to AO is layered. One login can cover every family GUI on a host, one family, or one area. The most specific login wins.

```visual
layout: title
title: "Logging in"
blocks:
- {type: lead, text: "the layered login", at: 1}
- {type: pills, items: ["host", "family", "area"], at: 2}
- {type: note, text: "the most specific wins", at: 3}
```

## 2. slide: Which icon logs in for what

**Shows:** A table: the ao family's icon — every family GUI on the host; a family's icon — that family; an area's icon — that area.

**Narration:** The ao family's account icon logs you in for every family GUI on the host. A family's own icon logs you in for that family alone, and an area's icon for that area. When two logins apply, the more specific one is used: an area's login before its family's, a family's before the host's.

```visual
blocks:
- type: table
  head: ["the icon of", "logs in for"]
  rows:
  - {cells: ["the ao family", "every family GUI on the host"], at: 1}
  - {cells: ["a family", "that family"], at: 2}
  - {cells: ["an area", "that area"], at: 3}
- {type: note, text: "the most specific login wins", at: 4}
```

## 3. slide: Reading the account icon

**Shows:** Two icons: red without a login, the account's initial after a login.

**Narration:** The account icon tells you where you stand. Red means there is no login for this window. After a login it shows the account's initial. Click it to log in, to see who you are, or to log out.

```visual
blocks:
- type: columns
  columns:
  - {head: "red", lines: ["no login"], at: 1}
  - {head: "an initial", lines: ["logged in as that account"], at: 2}
```

## 4. slide: The AI window's account

**Shows:** The AI window with its own account: the remote provider's, not the AO account.

**Narration:** One window is different: the AI window. Its account is the account of the remote AI provider, not your AO account. Logging in there does not log you in to AO, and your AO login does not give the AI window access.

```visual
blocks:
- {type: statement, text: "The AI window's account is the provider's — not the AO account.", at: 1}
```

## 5. slide: What to remember

**Shows:** Three lines.

**Narration:** To remember: logins are layered — host, family, area — and the most specific wins. Red means no login, an initial means logged in. And the AI window has its own provider account.

```visual
blocks:
- type: bullets
  items:
  - {text: "host · family · area — the most specific wins", at: 2}
  - {text: "red: no login — an initial: logged in", at: 3}
  - {text: "the AI window: the provider's account", at: 4}
```
