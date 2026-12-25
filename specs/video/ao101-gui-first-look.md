---
lesson: ao101-gui-first-look
title: "The GUI — one shell for every family"
---

# The GUI — one shell for every family

The video script of lesson ao101-gui-first-look (course AO101). The facts are those of
guip/README.md and guip/docs/md/master.md. Each scene's `visual` block is what the video build draws; the
`at` numbers are the narration's sentences, counted from 1.

## 1. slide: One shell

**Shows:** The title "The GUI" and the line "one daemon, one frontend, a GUI for every family".

**Narration:** AO has one GUI for every family. One daemon and one frontend give each family its own window, branded with that family's name and showing that family's commands. Learn it once, and you can work with every family the same way.

```visual
layout: title
title: "The GUI"
blocks:
- {type: lead, text: "one daemon · one frontend · every family", at: 1}
- {type: pills, items: ["AO PROT", "AO WFEN", "AO PKMG"], at: 2}
- {type: note, text: "branded per family", at: 3}
```

## 2. slide: The main surfaces

**Shows:** Three panes: Commands, Runs, Configuration — and the sdlc group beside them.

**Narration:** Three surfaces matter most. Commands lists what the family can do; each command opens as a form with its parameters. Runs shows what ran, what runs and what waits, with its child runs and its output. Configuration shows every setting with its value and where it comes from. The sdlc group adds the views for the people who build and test.

```visual
blocks:
- type: columns
  columns:
  - {head: "Commands", lines: ["what the family can do", "a form per command"], at: 1}
  - {head: "Runs", lines: ["what ran, runs, waits", "child runs · output"], at: 2}
  - {head: "Configuration", lines: ["every setting", "its value and source"], at: 3}
- {type: note, text: "the sdlc group: build and test views", at: 4}
```

## 3. slide: The GUI never runs a command

**Shows:** An arrow from the GUI's Submit button to the workflow engine's queue, and from there to the run.

**Narration:** One rule holds everywhere. When you submit a command in the GUI, the GUI does not run it. It queues the command for the workflow engine, which runs it like any other workflow. That is why a command started in the GUI shows up in the runs table, can wait for a calendar, and can be resumed at a failed step.

```visual
blocks:
- type: pills
  items: ["GUI: submit", "→ the workflow engine's queue", "→ the run"]
  at: 2
- {type: statement, text: "The GUI queues; the workflow engine runs.", at: 4}
```

## 4. slide: What to remember

**Shows:** Three lines: "one GUI for every family"; "Commands, Runs, Configuration"; "the GUI queues, the engine runs".

**Narration:** To remember: one GUI for every family. Commands, Runs and Configuration are the main surfaces. And the GUI only queues a command; the workflow engine runs it. In the operator course you will work in each of these windows.

```visual
blocks:
- type: bullets
  items:
  - {text: "one GUI for every family", at: 2}
  - {text: "Commands · Runs · Configuration", at: 3}
  - {text: "the GUI queues — the workflow engine runs", at: 4}
```
