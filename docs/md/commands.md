---
kind: reference
topic: commands
---

# AO Academy, partner certification — commands

*Every `aoex acpc` command.*

Every command takes `--output text|json`; `--catalogue DIR`
(`AO_ACPC_CATALOGUE`) reads another copy of the catalogue. Every
command reads only, except the graders, which run one read-only aoex
command, and the documents, which write the file their `--out` names.

| command | what it does |
|---|---|
| `aoex acpc list curriculums [--level L] [--track T] [--audience A] [--lessons]` | the courses by level — code, track, lessons, time, title, audience; `--lessons` lists the lessons |
| `aoex acpc show curriculum <id>` | a course (its outline), a module or a lesson in full: objectives, families, prerequisites, sources, the lab or the quiz |
| `aoex acpc outline curriculum <course> [--out FILE]` | a course as a document (Markdown): its modules and lessons with objectives, families and sources, every lab's setup, tasks and check, every quiz's questions — never an answer; written to `--out`, else printed |
| `aoex acpc show lab <lab>` | a lab: its setup, its tasks and the check that grades it |
| `aoex acpc check lab <lab> [--lab-dir DIR] [--aoex PATH] [--dry-run]` | GRADE a lab: its check command runs with `LAB` set to the lab directory (default `$AO_DATA/acpc/labs/<lab>`), the given aoex first on PATH; pass exits 0, fail 1 |
| `aoex acpc list certifications` | the certifications (level, exam, courses, validity) and the partner tiers |
| `aoex acpc show certification <certification>` | one certification in full |
| `aoex acpc certification plan <certification\|tier> [--fleet-root DIR] [--out FILE]` | the certification plan as a document (Markdown): what is held first, the courses in order with their lessons and time (read from the member that holds them in the fleet), the exam's written and practical parts, the validity and the renewal, the tiers it counts for; for a partner tier, the certified people it needs and the plan of every certification it counts |
| `aoex acpc show exam <exam>` | an exam's outline: time, passing score, the questions each pool gives, the practical tasks and their checks — never a question or an answer |
| `aoex acpc draw exam <exam> --seed N` | a paper: the questions the seed picks, with their choices, never the answers; the same seed gives the same paper |
| `aoex acpc grade exam --answers <sheet>` | GRADE an answer sheet (`{exam, seed, answers: {<id>: <letter>}}`) against the paper it names: the score, the questions wrong or missing; pass exits 0, fail 1 |
| `aoex acpc exam lab <exam> <task> [--lab-dir DIR] [--aoex PATH] [--dry-run]` | GRADE a practical task like a lab (default directory `$AO_DATA/acpc/exams/<exam>/<task>`) |
| `aoex acpc check [--fleet-root DIR]` | THE GATE: the catalogue against itself and against the fleet (the checkouts with `--fleet-root`, else `$AO_HOME`) — the certifications, tiers and exams among it, and actr's courses it names, read from actr in the fleet; errors exit 1 |
| `aoex acpc set \| get policy` | the fleet's parameter policies (ao-clap) |
