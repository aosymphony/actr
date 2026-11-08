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
- `--schedule S` binds it to a schedule: a schedule object's name, or a calendar expression (`daily 02:00`, `mon-fri 18:30`, a cron).
- `aoex wfen schedule map assign --family actr --command check --schedule S` binds it without storing a call.
- A schedule says only *when*; the parameters stay the command's (a parameter policy holds them under a name: [`policies.md`](policies.md)).
- `aoex actr video build --all-pilot` is the long one — every video lesson with a script; schedule it off hours.

## In the GUI

- Schedules → Time → Schedule list, Timeframes: the schedules a ACTR command is bound to.
- Schedules → Calendars: the days they may fire on ([`ao-wfen/docs/md/calendars.md`](../../../ao-wfen/docs/md/calendars.md)).
- Schedules → Events → Triggers: event starts — a file landing, another run ending.
- Plans → Schedule map: which ACTR command runs on which schedule.
