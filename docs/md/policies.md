---
kind: reference
topic: policies
---

# ACPC policies

*The stored, named parameters of AO Academy partner certification. ACPC's policies are the fleet's parameter policies (ao-clap `policy-lib`), the same model, store and precedence as [pkmg's](../../../ao-pkmg/docs/md/policies.md); the family has no entry policies and no governance file of its own.*

## Parameter policies

A parameter policy is one command's parameters with their values, under a name.

- A policy is keyed by command and name.
- The commands a policy may be set for: `certification`, `check`, `curriculum`, `exam`, `lab`.
- Only `check` has parameters a policy holds: `--fleet-root`, `--output`, `--workflow`, `--workload`.
- The other commands are subcommand-first verbs; a policy of one holds no parameter, and a parameter given is refused (`unknown key … not a parameter of <command>`).
- Every command has its **default policy**, named like the command; `default` is an alias of it.
- Every call takes its command's default policy unless it names another (`--policy P`) or none (`--policy none`).
- A parameter given on the call overrides the policy's value (a warning says so).

```sh
aoex acpc policy set --command check --name check --output json   # change check's default policy (merged)
aoex acpc policy get                                             # every stored policy
aoex acpc policy get --command check --name check
```

- `aoex acpc policy set --help --command C` lists every parameter a policy of C may hold.
- `policy set --dry-run` checks the policy and reports the version it would write; nothing is written.

## Setting and getting

| Command | What it does |
|---|---|
| `aoex acpc policy set --command C --name P --<param> V …` | the policy's next version |
| `aoex acpc policy get [--command C] [--name P[@n]] [--json]` | the stored policies, or one (`@n` a kept version); none stored is an error |

- The messages of the policy command are block 8000–8099 of `specs/msgs/messages.yaml` (`ACPC8…`), the same block in every family.

## Storage

- `$AO_DATA/acpc/policies/<command>/<name>.yaml` — a command's policies, the current version.
- `$AO_DATA/acpc/policies/<command>/versions/<name>.<n>.yaml` — every version set, kept.
