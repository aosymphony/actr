---
lesson: ao121-command-form
title: "The command window — parameters, policies, subcommands"
---

# The command window — parameters, policies, subcommands

The video script of lesson ao121-command-form (course AO121). The facts are those of
guip/README.md and guip/docs/md/processing.md §2. Each scene's `visual` block is what the video build draws; the
`at` numbers are the narration's sentences, counted from 1.

## 1. slide: A command is a form

**Shows:** The title "The command window" and a form with parameter groups.

**Narration:** In the GUI every command is a form. It comes from the command's card, so it has exactly the parameters the command line has. You fill it in and submit it, and the workflow engine runs it.

```visual
layout: title
title: "The command window"
blocks:
- {type: lead, text: "a command is a form, made from its card", at: 1}
```

## 2. slide: Parameter groups

**Shows:** Six groups: source, target, connection, workflow, workload, policy.

**Narration:** The parameters are grouped so that you find them quickly. Source and target say what is read and what is written. Connection says how a system is reached. Workflow and workload say how the engines run the command. Policy holds the stored policy the command uses.

```visual
blocks:
- {type: pills, items: [source, target, connection, workflow, workload, policy], at: 1}
- type: table
  head: [group, says]
  rows:
  - {cells: ["source · target", "what is read, what is written"], at: 2}
  - {cells: [connection, "how a system is reached"], at: 3}
  - {cells: ["workflow · workload", "how the engines run it"], at: 4}
  - {cells: [policy, "a stored set of values"], at: 5}
```

## 3. slide: Subcommands

**Shows:** One command row with its described subcommand rows below it, opened by a drill-down.

**Narration:** Some commands have subcommands. The commands window shows such a command as one row; drill down and its subcommands appear below it, each with its own description and its own form.

```visual
blocks:
- type: columns
  columns:
  - {head: "the command", lines: ["one row"], at: 1}
  - {head: "its subcommands", lines: ["rows below it", "each with its description and form"], at: 2}
```

## 4. slide: Policies instead of typing

**Shows:** A form with the policy field chosen and the other fields filled from it.

**Narration:** A policy is a stored set of parameter values. Choose one in the form, and its values fill the fields, so you do not type every parameter again. A value you give yourself overrides the policy's, and the command says so.

```visual
blocks:
- {type: statement, text: "Pick a policy — its values fill the form; your own value overrides it.", at: 1}
```

## 5. slide: What to remember

**Shows:** Three lines.

**Narration:** To remember: a command is a form made from its card. Its parameters are grouped. A command with subcommands drills down. And a policy fills the form for you.

```visual
blocks:
- type: bullets
  items:
  - {text: "a form from the card", at: 2}
  - {text: "grouped parameters", at: 3}
  - {text: "drill down to subcommands", at: 4}
  - {text: "a policy fills the form", at: 5}
```
