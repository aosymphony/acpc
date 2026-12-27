---
kind: reference
topic: policies
---

# ACPC policies

*The stored, named parameters of AO Academy partner certification. ACPC's policies are the fleet's parameter policies (clap `policy-lib`), the same model, store and precedence as in [every family](../../../ao/docs/md/policies.md#parameter-policies-in-every-family); the family has no entry policies and no governance file of its own.*

## Parameter policies

- A policy may be set for every command of the family except the policy commands themselves; `aoex acpc set policy --help` lists them, each with the parameters its policy holds.
- `--command` takes the whole name of the command: `--command "list renewals"`.
- The command's own name is its default policy; a parameter the command does not have is refused.

```sh
aoex acpc set policy --command check --name check --output json   # change check's default policy (merged)
aoex acpc get policy --command check --name check
```
