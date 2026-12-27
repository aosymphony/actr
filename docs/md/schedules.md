---
kind: reference
topic: schedules
---

# ACTR schedules

*When AO Academy customer training's commands run. ACTR ships no schedule of its own (no `specs/run/schedules/`, no card with `scheduled:`): a command runs when you start it or schedule it, with the workflow engine's schedules, calendars and triggers ([`wfen/docs/md/schedules.md`](../../../wfen/docs/md/schedules.md)).*

## Scheduling a command

```sh
# the gate, fired every night by the workflow engine
aoex wfen define schedule --schedule nightly-0300 --calendar 'daily 03:00'
aoex wfen schedule map assign --family actr --command check --schedule nightly-0300
aoex wfen schedule map list
```

- The schedule map runs the command's card, `specs/run/wf/atomic/check.yaml`, at every fire of the schedule; the schedule must exist first.
- `aoex wfen schedule map disable | enable | unassign actr.check@nightly-0300` switches the entry off, on, or removes it.
- `--save-command` and `--schedule` do not exist on this family's commands: `aoex-actr` is built on the fleet's shared parser, not on its router, so a call cannot be stored as a scheduled command.
- Schedules, calendars, triggers and the schedule map: [scheduling a command of any family](../../../ao/docs/md/schedules.md#scheduling-a-command-of-any-family).
- `aoex actr build video --all-pilot true` is the long one — every video lesson with a script; assign `build video` with `--param all-pilot=true` to a schedule off hours.

## In the GUI

- The schedule windows, the same in every family: [in the GUI](../../../ao/docs/md/schedules.md#in-the-gui).
