---
kind: reference
topic: scripts
---

# ACPC scripts

*The shell entry point of AO Academy partner certification and the scripts beside it. The commands themselves are in [`commands.md`](commands.md).*

## The entry point

- `scripts/aoex.sh` delegates every verb to the fleet driver: [the entry point](../../../ao-ao/docs/md/scripts.md#the-entry-point).

## No generator of its own

- This family's [`curriculum.md`](curriculum.md) is written by the suite's generator: `ao-acds/scripts/gen-curriculum.py --member ao-acpc` ([`../../../ao-acds/docs/md/scripts.md`](../../../ao-acds/docs/md/scripts.md)).

## The cards

- `specs/run/wf/atomic/` — one card per compiled command (17 of them), generated from `specs/run/cli/cli.yaml` by `ao-ao/scripts/build/gen-atomic-cards.py`; never edited by hand.
- `specs/example/wf/acpc-partner-certification.yaml` — the family's example workflow (`aoex wfen run -f specs/example/wf/acpc-partner-certification.yaml`).
- The family has no `scripts/wf/`: no shell forms of its cards.
- It has no `specs/provision/`: it provisions no provider ([`providers.md`](providers.md)).
