---
kind: reference
topic: providers
---

# ACPC providers

*The outside systems AO Academy partner certification works with. ACPC keeps no provider catalogue of its own (no `specs/provision/providers.yaml`) and provisions nothing: its catalogue is data compiled into the binary, and it reads the fleet.*

## What it reads

| What | For |
|---|---|
| the fleet's documents and commands | `check` proves every source and command the catalogue names — the checkouts under `--fleet-root`, else the installation under `$AO_HOME` |
| actr | the customer courses this catalogue names, read from actr in the fleet |
| `aoex` | `check lab` and `exam lab` run a lab's check command with it (`--aoex`, `AO_ACPC_AOEX`) |
