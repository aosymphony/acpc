---
kind: analysis
topic: promises
area: common
---

# AO Academy Partner Certification — the promise ledger

Every value, proposition and maxim of the acpc manifesto, held against the code and the catalogue.

| no | promise | state | evidence | the work that keeps it |
|---|---|---|---|---|
| V1 | **The practical task** over the remembered answer | kept | every exam has a practical part graded by `aoex` commands (`specs/catalogs/certification/exams/*.yaml: practical`); `aoex acpc exam lab`; `ao-acds/lib/src/check.rs: fn check` refuses a practical task whose check is not a real command | — |
| V2 | **The same exam rules for everyone** over the examiner's judgement | kept | `ao-acds/lib/src/exam.rs: fn draw` (seeded, the same on every host), `fn grade` (score against the stated passing score); test `a_paper_is_drawn_by_its_seed_and_graded_against_it` (`ao-acds/lib/src/tests.rs`) | — |
| V3 | **Certified people** over certified logos | partly kept | the tiers are defined by how many certified people hold which certification (`specs/catalogs/certification/certifications.yaml: tiers[].requires`, checked by `ao-acds/lib/src/check.rs: fn check_certification`); no record of a partner's certified people exists, so no tier is ever derived from people | a partner register: partners, their people and their certificates, with the tier computed from them |
| V4 | **A certificate renewed** over a certificate kept | partly kept | every certification states `validity-months` and `recertification`, refused when missing (`ao-acds/lib/src/check.rs: fn check_certification`); no certificate is issued or recorded, so none expires or is renewed | a certificate register: issue on a passed exam, expiry from `validity-months`, renewal by recertification, an expired certificate lapsing its tier |
| 1 | A certification says what a person can do with AO, at a level. | kept | `specs/catalogs/certification/certifications.yaml` (AOCP-OPR, AOCP-ADM, AOCP-ADV, each with `level` and `description`); `ao-acds/lib/src/check.rs: fn check_certification` refuses a level not in the vocabulary | — |
| 1.1 | Operator, administrator, advanced: each names the courses behind it and what is held first. | kept | `courses:` and `requires:` on each certification; `fn check_certification` refuses a certification without courses and a `requires` that names no certification; `aoex acpc certification plan`; test `certifications_and_exams_are_checked` | — |
| 2 | An exam is drawn and graded by rule. | kept | `ao-acds/lib/src/exam.rs: fn draw`, `fn grade`; `aoex acpc exam draw\|grade\|lab` (cards `specs/run/wf/atomic/exam.draw.yaml`, `exam.grade.yaml`, `exam.lab.yaml`) | — |
| 2.1 | The written paper is drawn from question pools by a seed; the same seed draws the same paper. | kept | `ao-acds/lib/src/exam.rs: fn draw` (splitmix64 `Rng`, a paper named by exam and seed, never stored); test `a_paper_is_drawn_by_its_seed_and_graded_against_it` | — |
| 2.2 | A practical task is graded by an `aoex` command, on a real host. | kept | `aoex acpc exam lab` runs the task's check on the candidate's host through `ao-acds/lib/src/lab.rs: fn grade`; `fn check` verifies each task's commands with `ao-acds/lib/src/fleet.rs: fn check_command` | — |
| 2.3 | The passing score is stated before the exam, not after. | kept | `passing-score` in each exam file (`specs/catalogs/certification/exams/AOCP-OPR-EXAM.yaml: passing-score: 75`), required 1–100 by `fn check_certification`; printed by `aoex acpc exam show` and carried on the drawn paper (`ao-acds/lib/src/exam.rs: struct Paper`) | — |
| 3 | Every question has its answer and its source. | kept | `ao-acds/lib/src/model.rs: struct ExamQuestion` (`answer`, `source` required); `ao-acds/lib/src/check.rs` refuses an answer outside the choices and resolves every question's source in the fleet (`fleet.check_source`) | — |
| 4 | A certificate holds for a time, and is renewed. | partly kept | the time and the renewal rule are stated per certification (`validity-months`, `recertification`); no certificate exists as a record with a date, an expiry or a renewal | a certificate register with issue date, expiry and renewal (see V4) |
| 4.1 | AO changes; what was proven once must be proven again. | partly kept | the recertification rules name "the exam of the current release line" (`specs/catalogs/certification/certifications.yaml`); nothing ties an exam to a release line or flags a certificate proven on an older one | exams tagged with the release line they test, and a certificate's line checked against the current one |
| 5 | A partner is what its certified people are. | partly kept | tiers by certified people are defined (`tiers[].requires: {certification, people}`); no partner's people are recorded | a partner register with the tier computed from its people's certificates (see V3) |
| 5.1 | A tier is reached by the people it has, not by what it declares. | partly kept | the requirement is data and checked for consistency (`fn check_certification`: "a requirement names how many people hold it"); nothing computes a partner's tier, so today a tier is only declared | `aoex acpc tier` computing a partner's tier from its certified people |
| 5.2 | The certified tier takes its customers' first-level support, and is trained for it. | kept | `tiers[certified].first-level-support: true` and the course AOP121 in AOCP-OPR's `courses` (`specs/catalogs/certification/certifications.yaml`; `specs/catalogs/curriculum/courses/AOP121.yaml`) | — |
| 6 | First-level support is a skill like any other: take the case, read the evidence, solve it or hand it on. | kept | `specs/catalogs/curriculum/courses/AOP121.yaml`: modules "Taking the case", "Reading the evidence" (two labs graded by `aoex` commands), "Solving or escalating", and a quiz | — |
| 7 | The certification is held to the suite's check, in the suite's format and vocabulary. | kept | `lib/src/lib.rs: fn catalogue` (the suite's `acds_lib::Catalogue`); `lib/src/tests.rs`: `the_embedded_catalogue_parses_and_checks_clean_alone`, `the_embedded_catalogue_checks_clean_against_the_fleet`; card `specs/run/wf/atomic/check.yaml` | — |
| M1 | *A certificate nobody can fail certifies nothing.* | kept | `ao-acds/lib/src/exam.rs: fn grade` (`passed: n > 0 && score >= exam.passing_score`); practical tasks fail on their check's exit status and output (`ao-acds/lib/src/lab.rs: fn grade`) | — |
| M2 | *The customer meets the partner's people, not the partner's badge.* | partly kept | the tiers are defined by people (`tiers[].requires`); without a record of a partner's certified people the badge is all there is | a partner register listing the certified people behind each tier (see V3) |

kept 13 · partly kept 7 · not yet kept 0
