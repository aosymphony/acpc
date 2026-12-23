---
kind: analysis
topic: promises
area: common
---

# AO Academy Partner Certification — the promise ledger

Every value, proposition and maxim of the acpc manifesto, held against the code and the catalogue.

| no | promise | state | evidence | the work that keeps it |
|---|---|---|---|---|
| V1 | **The practical task** over the remembered answer | kept | every exam has a practical part graded by `aoex` commands (`specs/catalogs/certification/exams/*.yaml: practical`); `aoex acpc exam lab`; `acds/lib/src/check.rs: fn check` refuses a practical task whose check is not a real command | — |
| V2 | **The same exam rules for everyone** over the examiner's judgement | kept | `acds/lib/src/exam.rs: fn draw` (seeded, the same on every host), `fn grade` (score against the stated passing score); test `a_paper_is_drawn_by_its_seed_and_graded_against_it` (`acds/lib/src/tests.rs`) | — |
| V3 | **Certified people** over certified logos | kept | the tiers are defined by how many certified people hold which certification (`specs/catalogs/certification/certifications.yaml: tiers[].requires`); the certificate register records each holder and partner and `acds/lib/src/register.rs: fn tier` derives the partner's tier from the holders whose certificate holds (`aoex acpc list partners`, `show partner`); test `the_tier_is_computed_and_renewals_are_listed` | — |
| V4 | **A certificate renewed** over a certificate kept | kept | `aoex acpc create certificate` issues on a passed exam with expiry from `validity-months`; a second certificate of the same certification replaces the last (`renews` / `renewed-by`); an expired one lapses its tier (`acds/lib/src/register.rs: fn state`); `aoex acpc list renewals` is the notice; test `a_certificate_is_issued_on_a_passed_exam_renewed_and_revoked` | — |
| 1 | A certification says what a person can do with AO, at a level. | kept | `specs/catalogs/certification/certifications.yaml` (AOCP-OPR, AOCP-ADM, AOCP-ADV, each with `level` and `description`); `acds/lib/src/check.rs: fn check_certification` refuses a level not in the vocabulary | — |
| 1.1 | Operator, administrator, advanced: each names the courses behind it and what is held first. | kept | `courses:` and `requires:` on each certification; `fn check_certification` refuses a certification without courses and a `requires` that names no certification; `aoex acpc certification plan`; test `certifications_and_exams_are_checked` | — |
| 2 | An exam is drawn and graded by rule. | kept | `acds/lib/src/exam.rs: fn draw`, `fn grade`; `aoex acpc draw exam`, `grade exam`, `exam lab` (cards `specs/run/wf/atomic/draw.exam.yaml`, `grade.exam.yaml`, `exam.lab.yaml`) | — |
| 2.1 | The written paper is drawn from question pools by a seed; the same seed draws the same paper. | kept | `acds/lib/src/exam.rs: fn draw` (splitmix64 `Rng`, a paper named by exam and seed, never stored); test `a_paper_is_drawn_by_its_seed_and_graded_against_it` | — |
| 2.2 | A practical task is graded by an `aoex` command, on a real host. | kept | `aoex acpc exam lab` runs the task's check on the candidate's host through `acds/lib/src/lab.rs: fn grade`; `fn check` verifies each task's commands with `acds/lib/src/fleet.rs: fn check_command` | — |
| 2.3 | The passing score is stated before the exam, not after. | kept | `passing-score` in each exam file (`specs/catalogs/certification/exams/AOCP-OPR-EXAM.yaml: passing-score: 75`), required 1–100 by `fn check_certification`; printed by `aoex acpc show exam` and carried on the drawn paper (`acds/lib/src/exam.rs: struct Paper`) | — |
| 3 | Every question has its answer and its source. | kept | `acds/lib/src/model.rs: struct ExamQuestion` (`answer`, `source` required); `acds/lib/src/check.rs` refuses an answer outside the choices and resolves every question's source in the fleet (`fleet.check_source`) | — |
| 4 | A certificate holds for a time, and is renewed. | kept | the register's certificate carries `issued`, `valid-until` (issued + `validity-months`), `renews`, `renewed-by`; states valid, expiring (60 days), expired, superseded, revoked (`acds/lib/src/register.rs`); scenario `certificate-register` | — |
| 4.1 | AO changes; what was proven once must be proven again. | kept | every exam carries `release-line` (`specs/catalogs/certification/exams/*.yaml`), checked by `acds/lib/src/check.rs`; the certificate carries the line it was proven on; `aoex acpc list renewals` lists a certificate proven on an older line than its exam's | — |
| 5 | A partner is what its certified people are. | kept | the register names each certificate's partner; `aoex acpc show partner` lists the certified people behind the tier | — |
| 5.1 | A tier is reached by the people it has, not by what it declares. | kept | `acds/lib/src/register.rs: fn tier` computes the tier from the holders whose certificate holds today and names what the next tier still needs; test `the_tier_is_computed_from_the_certified_people_that_hold_today` (acds-lib) | — |
| 5.2 | The certified tier takes its customers' first-level support, and is trained for it. | kept | `tiers[certified].first-level-support: true` and the course AOP121 in AOCP-OPR's `courses` (`specs/catalogs/certification/certifications.yaml`; `specs/catalogs/curriculum/courses/AOP121.yaml`) | — |
| 6 | First-level support is a skill like any other: take the case, read the evidence, solve it or hand it on. | kept | `specs/catalogs/curriculum/courses/AOP121.yaml`: modules "Taking the case", "Reading the evidence" (two labs graded by `aoex` commands), "Solving or escalating", and a quiz | — |
| 7 | The certification is held to the suite's check, in the suite's format and vocabulary. | kept | `lib/src/lib.rs: fn catalogue` (the suite's `acds_lib::Catalogue`); `lib/src/tests.rs`: `the_embedded_catalogue_parses_and_checks_clean_alone`, `the_embedded_catalogue_checks_clean_against_the_fleet`; card `specs/run/wf/atomic/check.yaml` | — |
| M1 | *A certificate nobody can fail certifies nothing.* | kept | `acds/lib/src/exam.rs: fn grade` (`passed: n > 0 && score >= exam.passing_score`); practical tasks fail on their check's exit status and output (`acds/lib/src/lab.rs: fn grade`) | — |
| M2 | *The customer meets the partner's people, not the partner's badge.* | kept | `aoex acpc show partner` names the certified people behind the tier; `aoex acpc export badge` issues the person's own Open Badges 3.0 credential, `verify badge` checks it against the register | — |

kept 20 · partly kept 0 · not yet kept 0
