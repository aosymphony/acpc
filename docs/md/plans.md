---
kind: reference
topic: plans
---

# ACPC plans

*What AO Academy partner certification will run, and when — as the workflow engine plans it. ACPC ships no plan and no project of its own; its scheduled commands stand in the engine's plan with every other family's ([`ao-wfen/docs/md/plans.md`](../../../ao-wfen/docs/md/plans.md)).*

## The plan

```sh
aoex wfen plan --hours 24              # what runs in the next 24 hours, with its expected end
```

- Each planned run of a ACPC command: its planned start, its expected end (from the runs before it), the resources it books.
- GUI: Plans → Definitions (the Gantt), Plans → Schedule map, Plans → Projects, Plans → Work.

## Projects and manual work

- A training or certification campaign is a **project** of the engine: one or more families, a start, an end and its milestones (`aoex wfen project define`).
- A step a person does — a learner's lab, a trainer's sign-off — is a `work:` step of a card, planned in `ao-proj` ([`ao-proj/docs/md/commands.md`](../../../ao-proj/docs/md/commands.md)).
- ACPC's cards have no `work:` step: its commands run unattended.

## Certification plans are documents

- `aoex acpc certification plan <certification|tier>` writes a learner's or a partner's **certification plan** (Markdown): the courses in order, the exam's parts, the validity and the renewal.
- It is a result of a run ([`results.md`](results.md)), not an engine plan.
