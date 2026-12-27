---
kind: reference
topic: results
---

# ACPC results

*What a run of AO Academy partner certification leaves behind for a person, in the three classes of results: outputs, statuses and events. The GUI shows them in Results; `aoex acpc list | show | open results` reads them.*

## Outputs

| Command | Result | Where |
|---|---|---|
| `outline curriculum <course> --out FILE` | **the course outline** (Markdown) | `--out` |
| `certification plan <certification|tier> --out FILE` | **the certification plan** (Markdown) | `--out` |
| `export badge <certificate> --out FILE` | **the credential** (Open Badges 3.0, JSON or a signed VC-JWT) | `--out` |

- The outline and the plan are declared in `specs/run/results.yaml` and folded into the cards' `results:`.
- A document command given no `--out` prints it: no result is recorded.
- The example workflow `acpc-partner-certification` writes its documents under `$AO_DATA/acpc/example/` and declares them as its results.

## Statuses

- **check** — the gate: errors exit 1, warnings are listed.
- **check lab** — a lab graded: pass exits 0, fail 1.
- **grade exam** — an answer sheet graded: the score and the questions wrong or missing; pass exits 0, fail 1.
- **exam lab** — a practical task graded: pass exits 0, fail 1.
- **list certificates**, **list renewals** — a certificate is valid, expiring, expired, superseded or revoked.

## Events

- Every run's messages (Results → Messages), each with its message id `ACPC<NNNN><I|W|E>`.
- The family's catalogue `specs/msgs/messages.yaml` holds the shared blocks only: the policy command (8001–8004) and the dry run (8120–8122).
