---
kind: reference
---

# AO Academy, partner certification — how it works

*The certifications, the exams and how they are graded, the partner tiers.*

## The certifications

| certification | level | holds first | the courses behind it | exam | valid |
|---|---|---|---|---|---|
| **AOCP-OPR** — AO Certified Partner, Operator | operator | — | AO101, AO102, AO121, AO122, AO123, AO124, AOP121 | AOCP-OPR-EXAM | 24 months |
| **AOCP-ADM** — AO Certified Partner, Administrator | administrator | AOCP-OPR | AO103, AO221 … AO226 | AOCP-ADM-EXAM | 24 months |
| **AOCP-ADV** — AO Certified Partner, Advanced | advanced | AOCP-ADM | AO321 … AO324 | AOCP-ADV-EXAM | 36 months |

A certificate is renewed before it expires by passing the exam of the
current release line again, or by earning the next level's certification
(`aoex acpc show certification <id>` says it per certification). The
courses are actr's (AO…) and acpc's own (AOP121, first-level support); the
learning paths `partner-operator`, `partner-administrator` and
`partner-advanced` of the suite (`aoex acds show path <path>`) take them in
an order their prerequisites allow.

## The exams

Every exam has two parts, and a candidate passes both.

- **The written part.** A paper is drawn from the exam's question pools by
  a seed the proctor chooses — each pool gives its number of questions,
  without repeats — and answered in the exam's time. The same exam and seed
  give the same paper, so a paper is named by the two and never stored; it
  never carries the answers. The candidate's answer sheet names the exam,
  the seed and an answer per question (`{exam, seed, answers: {<id>:
  <letter>}}`); `aoex acpc grade exam --answers <sheet>` draws the paper
  again and scores the sheet. It passes when the score reaches the exam's
  passing score.
- **The practical part.** Every task is done in a directory of the
  candidate's own (`${LAB}`) and graded by one read-only aoex command, like
  a lab: `aoex acpc exam lab <exam> <task>`.

| exam | written | passes at | practical tasks |
|---|---|---|---|
| AOCP-OPR-EXAM | 8 questions from 2 pools (12), 30 min | 75 % | back up a test tree and prove the chain; restore it and prove the restore byte for byte |
| AOCP-ADM-EXAM | 8 questions from 2 pools (12), 40 min | 75 % | read the estate's roles as a program would; the status of every daemon |
| AOCP-ADV-EXAM | 8 questions from 2 pools (10), 40 min | 80 % | write a compound card and validate it; a family's conformance evidence |

The pools are the exam's own — not the courses' practice quizzes — and every
answer cites the document it rests on, which `aoex acpc check` proves
exists. `aoex acpc show exam <exam>` gives the outline, never a question.

## The partner tiers

| tier | needs | first-level support |
|---|---|---|
| **registered** | — | no — its customers are supported by AO |
| **certified** | 2 × AOCP-OPR and 1 × AOCP-ADM | yes |
| **expert** | 2 × AOCP-ADM and 1 × AOCP-ADV | yes |

A tier counts the partner's people holding a valid, unexpired certificate.
A certified partner takes its customers' first-level support — the course
AOP121 teaches it: collect the facts of a case (the command, its numbered
messages, its run), read the evidence the estate keeps, fix and continue
the run where it stopped, or escalate with the evidence attached. The
counts are the academy's proposal; the commercial terms of a partnership
are not part of the academy.

THE CERTIFICATE REGISTER holds who holds which certificate, since when and
until when: `aoex acpc create certificate` issues one on a passed exam (the
graded sheet, every practical task, the certifications it requires held),
valid for the certification's `validity-months`, carrying the exam's release
line; a second one of the same certification renews (replaces) the first;
`revoke certificate` withdraws one. `list renewals` is the notice: expiring
within 60 days, expired, or proven on an older release line. The partner's
tier is computed from the register (`list partners`, `show partner`), and a
certificate is issued to its holder as an Open Badges 3.0 credential
(`export badge`, `verify badge`).

ITEM STATISTICS keep the pools honest: `aoex acpc report items <exam>
--sheets DIR` grades every answer sheet of the exam against the paper its
seed draws and gives per question the difficulty (the share answered right)
and the discrimination (the best 27 % of sheets against the weakest 27 %),
flagging a question too easy (above 0.90), too hard (below 0.20), not
discriminating (below 0.10 at ten sheets or more) or never drawn, and per
pool its draws and mean difficulty — the item review before the next
release line's exam.
