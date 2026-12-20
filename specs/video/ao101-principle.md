---
lesson: ao101-principle
title: The AO principle — activities and parameters
---

# The AO principle — activities and parameters

The video script of lesson ao101-principle (course AO101). The facts are
those of ao/docs/md/why-we-win.md §1.1, ao/docs/md/overview.md
(The AO principle) and ao/docs/md/principles.md. Each scene's `visual` block is what the video build
draws; the `at` numbers are the narration's sentences, counted from 1.

## 1. slide: One question, one answer

**Shows:** The title "The AO principle", the question "What can I do with it?" answered by "activities", and the line "An activity is made concrete by its parameters — nothing else."

**Narration:** Every AO family offers a set of activities. They answer one question: what can I do with it? To make an activity concrete, you give its parameters. Nothing else. There are no further configuration objects, wizards, job types or per-product object models.

```visual
layout: title
title: The AO principle
blocks:
- {type: lead, text: "What can I do with it?", at: 2}
- {type: pills, items: [activities], at: 2}
- {type: statement, text: "An activity is made concrete by its parameters — nothing else.", at: 3}
- {type: note, text: "no configuration objects · no wizards · no job types · no per-product object models", at: 5}
```

## 2. slide: An activity is a command

**Shows:** The form `aoex <family> <activity> --<parameter> <value> …`, then six calls of four families, the last one `aoex install --family prot`.

**Narration:** An activity is a command of a family. You run it as aoex, the family, and the activity. Protect has backup and restore. The pack substrate has pack. Migrate has run, and discover has discover. Even installing a family is an activity, with the family as its parameter. What changes between families is the activity's name and its parameters. How it is called does not change.

```visual
blocks:
- {type: code, big: true, lines: ["aoex <family> <activity> --<parameter> <value> …"], at: 1}
- type: code
  lines:
  - {text: "aoex prot backup  --source /data/home --source-type fs --target /backup/home/chain --target-type fs --target-copy-policy none", at: 3}
  - {text: "aoex prot restore --source /backup/home/chain --target /restore/home", at: 3}
  - {text: "aoex pkmg pack    --source /data/home --source-type fs --target /backup/home/chain --target-type fs --target-copy-policy none --mode delta", at: 4}
  - {text: "aoex migr run     --kind db --source oracle://… --target postgresql://…", at: 5}
  - {text: "aoex disc discover --kind fs --source /data", at: 5}
  - {text: "aoex install --family prot", at: 6}
- {type: note, text: "what changes: the activity's name and its parameters — what does not: how it is called", at: 7}
```

## 3. slide: Three kinds of activity

**Shows:** A table of the three kinds — atomic, compound, complex — with what each is and an example; below, "a card's steps are not activities".

**Narration:** An activity is one of three kinds. An atomic activity is the family's own compiled command, for example pkmg verify. A compound activity is a workflow card whose steps are commands, such as prot backup, whose step is pkmg pack. A complex activity is a preset: the same activity with some parameters already given, such as restore oracle rman. The steps a card calls internally are not activities. They are never listed and never asked for.

```visual
blocks:
- type: table
  head: [kind, what it is, example]
  rows:
  - {cells: [atomic, "the family's own compiled command", "aoex pkmg verify"], at: 2}
  - {cells: [compound, "a workflow card whose steps are commands", "aoex prot backup → aoex pkmg pack"], at: 3}
  - {cells: [complex, "a preset: the activity with some parameters given", "restore-oracle-rman = restore, target an Oracle database"], at: 4}
- {type: note, text: "a step a card calls internally is not an activity — never listed, never asked for", at: 5}
```

## 4. slide: What a parameter is

**Shows:** The card declares every parameter, its default and whether it is a must; the values come from the call's flags, a stored policy or the environment; a parameter without a value is not passed; a missing must is asked for at a terminal and refused without one.

**Narration:** The card of an activity declares its whole parameter surface: every parameter, its default, and whether it is a must. Values come from the flags of the call, from a stored policy, or from the environment. A parameter without a value is not passed at all. A missing must is asked for at a terminal, and refused without one.

```visual
blocks:
- type: cards
  cards:
  - {head: "the card declares", body: "every parameter · its default · must or not", at: 1}
  - {head: "values come from", body: "the call's flags · a stored policy · the environment", at: 2}
  - {head: "no value", body: "the parameter is not passed at all", at: 3}
  - {head: "a missing must", body: "asked for at a terminal — refused without one", at: 4}
```

## 5. term: The same parameters, one level down

**Shows:** A terminal: `aoex prot backup --help` and `aoex pkmg pack --help`, each narrowed to the lines of `--source`, `--target` and `--mode`.

**Narration:** Here is the compound activity backup, and the atomic activity pack underneath it. Both take a source, a target and a mode. Backup's one step is pack, handed every parameter of pack. A user who knows the activity on the command line knows it as a step.

```visual
commands:
- run: aoex prot backup --help
  keep: '^\s+--(source|target|mode) '
  at: 1
- run: aoex pkmg pack --help
  keep: '^\s+--(source|target|mode) '
  after: 1
  at: 1
note: "--help output narrowed to --source, --target and --mode, each line cut at 100 characters"
```

## 6. slide: Making it concrete, and keeping it

**Shows:** Three rows — the call; a parameter policy (`set policy --command <activity> --name P …`, used as `--policy P`); a stored command (`--save-command`, run by its name) — and the note "a schedule only says when".

**Narration:** There are three ways to make an activity concrete, and each of them is parameters. The call itself gives the values. A parameter policy keeps one activity's parameters with their values under a name. You use it with the policy flag, and a flag on the call wins over it. A stored command keeps the call itself, and runs by its name. A schedule only says when. It never carries parameters.

```visual
blocks:
- type: table
  head: ["", what it holds, how it is made]
  rows:
  - {cells: [the call, "the activity and its parameter values", "aoex <family> <activity> --… …"], at: 2}
  - {cells: [a parameter policy, "one activity's parameters with their values, under a name", "set policy --command <activity> --name P …  ·  used as --policy P"], at: 3}
  - {cells: [a stored command, "the call itself, with its values or a policy", "the call with --save-command NAME  ·  run as aoex <family> NAME"], at: 5}
- {type: note, text: "a schedule only says when — it never carries parameters", at: 6}
```

## 7. gui: The same activity in the GUI

**Shows:** The prot GUI: the Commands list with the family's activities, then backup's command window — every parameter a field, the must fields marked, the command line it will run.

**Narration:** The GUI offers the same activities. The Commands window lists a family's activities, with their presets under them. Pick one, and its command window opens. Every parameter is a field of a form, and the must fields are marked. The window shows the exact command line it will run, so the form and the command line are one thing. A command started in the GUI is queued for the workflow engine, never run by the GUI itself.

```visual
family: prot
shots:
- at: 1
  steps: [{click: "text=Commands"}]
  caption: "Commands — the family's activities"
- at: 3
  steps: [{click-row: "Back Up a Source into a Chain", cell: 2}]
  highlight: "text=aoex prot backup"
  caption: "backup — every parameter a field, the musts marked *"
- at: 6
  caption: "started here, it is queued for the workflow engine"
```

## 8. slide: The principles that follow

**Shows:** The principles that follow from the first, as eight cards in three columns: every surface; AO's own engines; open, provable data; families compose (the estate a family too); rights; standards as data; honesty; learnable.

**Narration:** The other AO principles follow from this one. The same activity is a command line, a form, a workflow step and a scheduled job. Compound activities run on AO's own workflow engine, and every run is recorded. What AO writes can be read and proven without AO. Families compose through each other's activities, and installing AO uses the same model. Every changing activity knows who asked for it. Standards are written down as data and checked. Every claim cites its evidence, including where AO is behind. And because every family has the same shape, AO can be learned as one thing.

```visual
blocks:
- type: cards
  columns: 3
  cards:
  - {head: "every surface", body: "a command line, a form, a workflow step, a scheduled job", at: 2}
  - {head: "AO's own engines", body: "workflows on wfen, every run recorded", at: 3}
  - {head: "open, provable data", body: "read and proven without AO", at: 4}
  - {head: "families compose", body: "the estate is a family too", at: 5}
  - {head: "rights", body: "who asked, whether they may", at: 6}
  - {head: "standards as data", body: "written down and checked", at: 7}
  - {head: "honesty", body: "every claim cites its evidence", at: 8}
  - {head: "learnable", body: "every family has the same shape", at: 9}
- {type: note, text: "ao/docs/md/principles.md", at: 1}
```

## 9. slide: What to remember

**Shows:** Three lines: "every family offers activities — what can I do with it?"; "an activity is made concrete by its parameters, nothing else"; "one activity: a command line, a form in the GUI, a step of a workflow".

**Narration:** Three things to remember. Every family offers activities, which answer the question: what can I do with it? An activity is made concrete by its parameters, and nothing else. And the same activity is a command line call, a form in the GUI, and a step of a workflow.

```visual
blocks:
- type: bullets
  items:
  - {text: "every family offers activities — what can I do with it?", at: 2}
  - {text: "an activity is made concrete by its parameters, nothing else", at: 3}
  - {text: "one activity: a command line, a form in the GUI, a step of a workflow", at: 4}
```
