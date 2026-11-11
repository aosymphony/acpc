---
kind: reference
topic: schedules
---

# ACPC schedules

*When AO Academy partner certification's commands run. ACPC ships no schedule of its own (no `specs/run/schedules/`, no card with `scheduled:`): a command runs when you start it or schedule it, with the workflow engine's schedules, calendars and triggers ([`ao-wfen/docs/md/schedules.md`](../../../ao-wfen/docs/md/schedules.md)).*

## Scheduling a command

```sh
# the gate, stored under a name and fired every night
aoex acpc check --save-command acpc-check-nightly --schedule 'daily 03:00'
```

- `--save-command NAME` stores the call with its values as a **stored command**, run by its name: `aoex acpc acpc-check-nightly`.
- Stored commands, `--schedule`, what a scheduled call must name, calendars and triggers: [scheduling a command of any family](../../../ao-ao/docs/md/schedules.md#scheduling-a-command-of-any-family).

## In the GUI

- The schedule windows, the same in every family: [in the GUI](../../../ao-ao/docs/md/schedules.md#in-the-gui).
