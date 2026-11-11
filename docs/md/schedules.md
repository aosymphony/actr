---
kind: reference
topic: schedules
---

# ACTR schedules

*When AO Academy customer training's commands run. ACTR ships no schedule of its own (no `specs/run/schedules/`, no card with `scheduled:`): a command runs when you start it or schedule it, with the workflow engine's schedules, calendars and triggers ([`ao-wfen/docs/md/schedules.md`](../../../ao-wfen/docs/md/schedules.md)).*

## Scheduling a command

```sh
# the gate, stored under a name and fired every night
aoex actr check --save-command actr-check-nightly --schedule 'daily 03:00'
```

- `--save-command NAME` stores the call with its values as a **stored command**, run by its name: `aoex actr actr-check-nightly`.
- Stored commands, `--schedule`, what a scheduled call must name, calendars and triggers: [scheduling a command of any family](../../../ao-ao/docs/md/schedules.md#scheduling-a-command-of-any-family).
- `aoex actr video build --all-pilot` is the long one — every video lesson with a script; schedule it off hours.

## In the GUI

- The schedule windows, the same in every family: [in the GUI](../../../ao-ao/docs/md/schedules.md#in-the-gui).
