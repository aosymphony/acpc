# ACPC examples

What ships under `specs/example`: one runnable workflow per example (`wf/`). This page is what the GUI's examples documents window shows for the acpc family.

- Every example runs in its own sandbox: `AO_HOME`, `AO_DATA` and `HOME` are directories of the run.

## Run them

```sh
aoex sdlc run example --family acpc --list-only true          # the examples by name
aoex sdlc run example --family acpc             # every example, as a smoke test
aoex sdlc run example --family acpc --name set-policy-get-policy
```

## The examples

| Example | Command | What it shows |
|---|---|---|
| `acpc-partner-certification` | — | ACPC — the partner certification material as documents: the plan of the partner tier DEMO_TIER, the certification plan of CERTIFICATION, the partner support course COURSE as a course outline, and a practice paper of EXAM drawn by SEED. PARAMETERS the tier and the certification whose plans are written, the course whose outline is written, the exam and the seed of the practice paper, the fleet the plans read the courses' titles from (FLEET_ROOT; empty = the installation), the output format of what each step prints, and where the documents land (DEMO_DOCS). STEPS 1 the-partner-plan 2 the-certification-plan 3 the-support-course 4 a-practice-paper EXPECTED every run ok; four documents in DEMO_DOCS, written by this run: partner-plan-<tier>.md, certification-plan-<certification>.md, <course>-outline.md, <exam>-paper-<seed>.txt. The practice paper holds the questions and their choices, never the answers. NEEDS acpc; for the courses' titles in the plans, actr in the fleet (else the plans name the courses by their codes); a few kilobytes under $AO_DATA. |

## Policies — group `govern`

| Example | Command | What it shows |
|---|---|---|
| `set-policy-get-policy` | `set policy`, `get policy` | the parameters of `list curricula` (--lessons true) stored as policy `with-lessons`: a dry run, version 1, version 2, shown by `get policy` (all, by name, by name@version, JSON); a foreign flag and an unknown name refused |
