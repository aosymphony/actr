---
lesson: ao222-accounts
title: "Users, roles, MFA and sessions"
---

# Users, roles, MFA and sessions

The video script of lesson ao222-accounts (course AO222). The facts are those of
usrm/README.md and usrm/docs/md/maintaining-roles.md. Each scene's `visual` block is what the video build draws; the
`at` numbers are the narration's sentences, counted from 1.

## 1. slide: The account plane

**Shows:** The title "Users and roles" and four pills: users, roles, two factors, sessions.

**Narration:** The user family is AO's account plane: who may log in, and what each account may do.

```visual
layout: title
title: "Users and roles"
blocks:
- {type: lead, text: "the account plane", at: 1}
- {type: pills, items: ["users", "roles", "two factors", "sessions"], at: 2}
```

## 2. slide: Roles are sets of permissions

**Shows:** A user store, a roles file with roles as sets of permissions, and the default roles.

**Narration:** Accounts live in the user store. What an account may do comes from its roles, and a role is a set of permissions written in the roles file. AO ships default roles; an administrator adds roles by editing that file, and every family reads the same one.

```visual
blocks:
- type: columns
  columns:
  - {head: "the user store", lines: ["the accounts"], at: 1}
  - {head: "the roles file", lines: ["roles = sets of permissions", "default roles shipped"], at: 2}
```

## 3. slide: Two factors, stateless sessions

**Shows:** A login with a password and a TOTP code; a session revoked everywhere on logout.

**Narration:** A login takes two factors: the password and a time-based one-time code. The session it opens is stateless, so every family can check it on its own. Log out, and the session is revoked everywhere at once.

```visual
blocks:
- type: columns
  columns:
  - {head: "login", lines: ["password", "time-based code"], at: 1}
  - {head: "session", lines: ["stateless", "revoked everywhere on logout"], at: 2}
```

## 4. term: Roles on the command line

**Shows:** A terminal: `aoex usrm role list`.

**Narration:** On the command line, aoex usrm role list shows the roles of the estate.

```visual
commands:
- run: aoex usrm role list
  at: 2
note: "the roles"
```

## 5. slide: What to remember

**Shows:** Three lines.

**Narration:** To remember: roles are sets of permissions in one roles file. Logins take two factors. And a logout ends the session everywhere.

```visual
blocks:
- type: bullets
  items:
  - {text: "roles = sets of permissions, one roles file", at: 2}
  - {text: "two factors", at: 3}
  - {text: "stateless sessions, revoked everywhere", at: 4}
```
