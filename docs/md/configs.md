---
kind: reference
topic: configs
---

# AO Academy, partner certification — configuration

*What `aoex acpc` reads besides its arguments.*

| setting | where | what |
|---|---|---|
| `AO_ACPC_CATALOGUE` | environment (or `--catalogue`) | a catalogue directory read instead of the compiled-in copy |
| `AO_ACPC_AOEX` | environment (or `--aoex`) | the aoex a lab or a practical task is graded with |
| `AO_HOME` | environment | the installation `check` reads without `--fleet-root` (default `/appl/ao`) |
| `AO_DATA` | environment | the root of its working directories, `$AO_DATA/acpc/` — exams (default directories of the practical tasks) (default `/dat/ao`) |

`aoex acpc` keeps no state. The parameter policies of
`policy set | get` are the fleet's (ao-clap).
