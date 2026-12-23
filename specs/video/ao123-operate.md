---
lesson: ao123-operate
title: "Hold, release, skip, rerun, resume"
---

# Hold, release, skip, rerun, resume

The video script of lesson ao123-operate (course AO123). The facts are those of
wfen/docs/md/commands.md §10.7. Each scene's `visual` block is what the video build draws; the
`at` numbers are the narration's sentences, counted from 1.

## 1. slide: Operating runs

**Shows:** The title "Operating runs" and five pills: hold, release, skip, rerun, resume.

**Narration:** An operator steers runs with five acts: hold, release, skip, rerun and resume. Each is a command of the workflow engine, and each is also in the runs table.

```visual
layout: title
title: "Operating runs"
blocks:
- {type: lead, text: "five acts of the workflow engine", at: 1}
- {type: pills, items: ["hold", "release", "skip", "rerun", "resume"], at: 2}
```

## 2. slide: Hold and release

**Shows:** A queued request held in its queue, then released.

**Narration:** Hold keeps a queued request in its queue: it does not start until you release it. Use it when a system it needs is down, or when a run must wait for a person.

```visual
blocks:
- type: columns
  columns:
  - {head: "hold", lines: ["a queued request stays in its queue"], at: 1}
  - {head: "release", lines: ["it may start"], at: 2}
```

## 3. slide: Skip, rerun, resume

**Shows:** Three rows: skip a step not started; rerun from a step with changed values; resume a failed run at its failed step.

**Narration:** Skip passes over a step that has not started. Rerun from a step starts the run again from there, and you may change values for it. Resume continues a failed run at its failed step, keeping what already succeeded.

```visual
blocks:
- type: table
  head: ["act", "does"]
  rows:
  - {cells: ["skip", "passes a step not started yet"], at: 1}
  - {cells: ["rerun from a step", "again from there, values may change"], at: 2}
  - {cells: ["resume", "continues at the failed step"], at: 3}
```

## 4. slide: The same in the GUI

**Shows:** The runs table's act pull-down with the five acts.

**Narration:** Everything you can do on the command line you can do in the runs table, from the act pull-down of a run's row. The table then shows the run's new state.

```visual
blocks:
- {type: statement, text: "The act pull-down: the same five acts.", at: 1}
```

## 5. slide: What to remember

**Shows:** Three lines.

**Narration:** To remember: hold and release keep a request waiting and let it go. Skip, rerun and resume steer a run around a problem. And all of them are in the runs table too.

```visual
blocks:
- type: bullets
  items:
  - {text: "hold · release", at: 2}
  - {text: "skip · rerun from a step · resume", at: 3}
  - {text: "the same acts in the runs table", at: 4}
```
