---
kind: reference
topic: policies
---

# ACPC policies

*The stored, named parameters of AO Academy partner certification. ACPC's policies are the fleet's parameter policies (ao-clap `policy-lib`), the same model, store and precedence as in [every family](../../../ao-ao/docs/md/policies.md#parameter-policies-in-every-family); the family has no entry policies and no governance file of its own.*

## Parameter policies

- The commands a policy may be set for: `certification`, `check`, `curriculum`, `exam`, `lab`.
- Only `check` has parameters a policy holds: `--fleet-root`, `--output`, `--workflow`, `--workload`.
- The other commands are subcommand-first verbs; a policy of one holds no parameter, and a parameter given is refused (`unknown key … not a parameter of <command>`).

```sh
aoex acpc policy set --command check --name check --output json   # change check's default policy (merged)
aoex acpc policy get --command check --name check
```
