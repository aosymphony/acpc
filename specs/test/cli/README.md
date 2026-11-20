# acpc — the CLI scenario suite

`scenarios.tab` is the table: one row per scenario, with its tier (single
command, or a journey). `scripts/aoex.sh acpc test cli all` executes them, one
sandbox each, reporting by name — exit 77 from a case means SKIP.

Scenarios are WORKFLOWS: `wf/<name>.yaml` is the scenario, and the shell
half is a thin launcher. Every scenario runs in its own `$CASE_TMP` with a
scratch AO_HOME and AO_DATA (ao-util's lib.sh). `aoex acpc` writes nothing;
`grade exam` is shown with a small catalogue of the scenario's own whose
answers it knows — no shipped answer is written into a scenario — and
`exam lab` runs a practical task's check against a stand-in `aoex`
(`--aoex`). The check of the catalogue against the fleet (actr's courses
among it) is a cargo test (`acpc-lib`,
the_embedded_catalogue_checks_clean_against_the_fleet).
