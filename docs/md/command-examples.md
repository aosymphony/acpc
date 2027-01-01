---
kind: reference
title: ACPC — examples of every command
---

# ACPC: examples of every command

23 commands, 53 examples. Find the task in the list, copy the call, change the names.

Names, paths and addresses are examples (`example.com`, `192.0.2.x`, `/srv/demo`). A secret is always a reference (`safe://…`, `file:…`, `env:…`), never a value.

What stands behind an example:

- **tested in** a scenario: the test suite runs a call with these parameters; names and paths are replaced here. *Needs the real system* means the scenario runs only where that system is present.
- **checked against the command's parameters**: every name and value is accepted, but nobody ran this call in a test.

Every parameter of a command: `aoex acpc <command> --help`. The tests: [`tests.md`](tests.md).

## Find a task

**Look** (see, changing nothing)

| You want to | Command |
|---|---|
| List the certificates of the register | [`list certificates`](#acpc-list-certificates) |
| One certificate in full | [`show certificate`](#acpc-show-certificate) |
| List the certifications and the partner tiers | [`list certifications`](#acpc-list-certifications) |
| One certification in full | [`show certification`](#acpc-show-certification) |
| Write the certification plan of a certification or a partner tier as a document | [`certification plan`](#acpc-certification-plan) |
| List the courses by level, or their lessons | [`list curricula`](#acpc-list-curricula) |
| One course (its outline), module or lesson in full: objectives, families, prerequisites, sources | [`show curriculum`](#acpc-show-curriculum) |
| Write a course as a document | [`outline curriculum`](#acpc-outline-curriculum) |
| Show an exam's outline | [`show exam`](#acpc-show-exam) |
| Report the item statistics of an exam from its answer sheets | [`report items`](#acpc-report-items) |
| A lab: its setup, tasks and the check that grades it | [`show lab`](#acpc-show-lab) |
| List the partners of the register with the tier computed from their certified people | [`list partners`](#acpc-list-partners) |
| One partner: the tier computed from its certified people, who holds what, what the next tier still needs | [`show partner`](#acpc-show-partner) |
| List the certificates due for renewal | [`list renewals`](#acpc-list-renewals) |

**Check** (judge whether it is right)

| You want to | Command |
|---|---|
| Verify an Open Badges 3.0 credential | [`verify badge`](#acpc-verify-badge) |
| Grade an answer sheet against the exam paper it names | [`grade exam`](#acpc-grade-exam) |
| Grade a practical exam task like a lab, by running its check command | [`exam lab`](#acpc-exam-lab) |
| Grade a lab by running its check command | [`check lab`](#acpc-check-lab) |
| Check the catalogue and every reference it makes into the fleet | [`check`](#acpc-check) |

**Make & delete** (AO makes something new, or deletes it)

| You want to | Command |
|---|---|
| Issue a certificate on a passed exam | [`create certificate`](#acpc-create-certificate) |
| Draw a paper: the questions the seed picks from every pool, with their choices | [`draw exam`](#acpc-draw-exam) |

**Move data** (content in or out)

| You want to | Command |
|---|---|
| Export a certificate as an Open Badges 3.0 credential | [`export badge`](#acpc-export-badge) |

**Decide** (approve, sign, hand over)

| You want to | Command |
|---|---|
| Revoke a certificate | [`revoke certificate`](#acpc-revoke-certificate) |

## Look

### acpc list certificates

**List the certificates of the register**

```sh
aoex acpc list certificates
```

Result: One line per certificate: id, certification, holder, partner, issued and valid until, state. Checked against the command's parameters.

**Read the catalogue from this directory; only this holder's**

```sh
aoex acpc --catalogue /srv/demo/cat list certificates --holder ann
```

Shows: `--catalogue`, `--holder`. Tested in [`certificate-register`](../../specs/test/cli/wf/certificate-register.yaml).

**The answer as JSON, for a script**

```sh
aoex acpc list certificates --output json
```

Shows: `--output json`. Checked against the command's parameters.

### acpc show certificate

**One certificate in full**

```sh
aoex acpc show certificate T-OPR-0001
```

Result: Holder, partner, exam, dates, state and when to renew. Checked against the command's parameters.

**The answer as JSON, for a script; read the catalogue from this directory**

```sh
aoex acpc --catalogue /srv/demo/cat show certificate T-OPR-0001 --output json
```

Shows: `--catalogue`, `--output json`. Tested in [`certificate-register`](../../specs/test/cli/wf/certificate-register.yaml).

### acpc list certifications

**List the certifications and the partner tiers**

```sh
aoex acpc list certifications
```

Result: The certifications with level, exam, courses and validity, then the partner tiers with what each needs. Checked against the command's parameters.

**The answer as JSON, for a script**

```sh
aoex acpc list certifications --output json
```

Shows: `--output json`. Tested in [`certification-and-exams`](../../specs/test/cli/wf/certification-and-exams.yaml).

### acpc show certification

**One certification in full**

```sh
aoex acpc show certification AOCP-ADM
```

Result: The courses, what is held first, the exam, the validity and how it is renewed. Tested in [`certification-and-exams`](../../specs/test/cli/wf/certification-and-exams.yaml).

**The answer as JSON, for a script**

```sh
aoex acpc show certification AOCP-ADM --output json
```

Shows: `--output json`. Checked against the command's parameters.

### acpc certification plan

**Write the certification plan of a certification or a partner tier as a document**

```sh
aoex acpc certification plan AOCP-OPR
```

Result: The plan as Markdown: what is held first, the courses with their time, the exam and its practical tasks. Checked against the command's parameters.

**Write the result to a file or directory**

```sh
aoex acpc certification plan AOCP-OPR --out /srv/demo/opr-plan.md
```

Shows: `--out`. Tested in [`curriculum-and-labs`](../../specs/test/cli/wf/curriculum-and-labs.yaml).

### acpc list curricula

**List the courses by level, or their lessons**

```sh
aoex acpc list curricula
```

Result: One line per course: code, track, lessons, minutes, title, audience. Checked against the command's parameters.

**List the lessons, not the courses; only this level**

```sh
aoex acpc list curricula --lessons true --level operator
```

Shows: `--lessons true`, `--level`. Tested in [`curriculum-and-labs`](../../specs/test/cli/wf/curriculum-and-labs.yaml).

**The answer as JSON, for a script**

```sh
aoex acpc list curricula --output json
```

Shows: `--output json`. Tested in [`curriculum-and-labs`](../../specs/test/cli/wf/curriculum-and-labs.yaml).

### acpc show curriculum

**One course (its outline), module or lesson in full: objectives, families, prerequisites, sources**

```sh
aoex acpc show curriculum AOP121
```

Result: The text `take first: AO122, AO123` and `aop121-find-the-run`. Tested in [`curriculum-and-labs`](../../specs/test/cli/wf/curriculum-and-labs.yaml).

**The answer as JSON, for a script**

```sh
aoex acpc show curriculum aop121-find-the-run --output json
```

Shows: `--output json`. Result: The text `aop121-find-the-run`. Tested in [`curriculum-and-labs`](../../specs/test/cli/wf/curriculum-and-labs.yaml).

### acpc outline curriculum

**Write a course as a document**

```sh
aoex acpc outline curriculum AOP121
```

Result: The course as Markdown: modules and lessons with their objectives, labs and quizzes. Checked against the command's parameters.

**Write the result to a file or directory**

```sh
aoex acpc outline curriculum AOP121 --out /srv/demo/aop121.md
```

Shows: `--out`. Tested in [`curriculum-and-labs`](../../specs/test/cli/wf/curriculum-and-labs.yaml).

### acpc show exam

**Show an exam's outline**

```sh
aoex acpc show exam AOCP-OPR-EXAM
```

Result: The time, the passing score, the questions per pool and the practical tasks, never a question. Checked against the command's parameters.

**The answer as JSON, for a script**

```sh
aoex acpc show exam AOCP-OPR-EXAM --output json
```

Shows: `--output json`. Tested in [`certification-and-exams`](../../specs/test/cli/wf/certification-and-exams.yaml).

### acpc report items

**Report the item statistics of an exam from its answer sheets**

```sh
aoex acpc --catalogue /srv/demo/cat report items T-EXAM --sheets /srv/demo/sheets
```

Shows: `--catalogue`, `--sheets`. Result: `<exam> <n> sheet(s), <n> passed, mean score <n> %`, then per question: times drawn, share of right answers, discrimination. Tested in [`item-statistics`](../../specs/test/cli/wf/item-statistics.yaml).

**The answer as JSON, for a script**

```sh
aoex acpc --catalogue /srv/demo/cat report items T-EXAM --sheets /srv/demo/sheets --output json
```

Shows: `--output json`. Tested in [`item-statistics`](../../specs/test/cli/wf/item-statistics.yaml).

**Refused: NO-EXAM: no such exam**

```sh
aoex acpc --catalogue /srv/demo/cat report items NO-EXAM --sheets /srv/demo/sheets
```

Shows: a call that fails. Result: The text `NO-EXAM: no such exam`. Tested in [`item-statistics`](../../specs/test/cli/wf/item-statistics.yaml).

### acpc show lab

**A lab: its setup, tasks and the check that grades it**

```sh
aoex acpc show lab aop121-find-the-run
```

Result: The setup, the tasks and the check that grades it. Tested in [`curriculum-and-labs`](../../specs/test/cli/wf/curriculum-and-labs.yaml).

**The answer as JSON, for a script**

```sh
aoex acpc show lab ao124-restore-verify --output json
```

Shows: `--output json`. Checked against the command's parameters.

**A call that ends with an error**

```sh
aoex acpc show lab aop121-the-facts
```

Shows: a call that fails. Result: The text `not a lab`. Tested in [`curriculum-and-labs`](../../specs/test/cli/wf/curriculum-and-labs.yaml).

### acpc list partners

**List the partners of the register with the tier computed from their certified people**

```sh
aoex acpc list partners
```

Result: `<partner> tier <name> <n> certificate(s) held` per partner, then `<n> partner(s)`. Checked against the command's parameters.

**The answer as JSON, for a script; read the catalogue from this directory**

```sh
aoex acpc --catalogue /srv/demo/cat list partners --output json
```

Shows: `--catalogue`, `--output json`. Tested in [`certificate-register`](../../specs/test/cli/wf/certificate-register.yaml).

### acpc show partner

**One partner: the tier computed from its certified people, who holds what, what the next tier still needs**

```sh
aoex acpc show partner example-partner
```

Result: `<partner> tier <name>`, who holds what, and `next tier …` with what it still needs. Checked against the command's parameters.

**Read the catalogue from this directory**

```sh
aoex acpc --catalogue /srv/demo/cat show partner p1
```

Shows: `--catalogue`. Tested in [`certificate-register`](../../specs/test/cli/wf/certificate-register.yaml).

### acpc list renewals

**List the certificates due for renewal**

```sh
aoex acpc list renewals
```

Result: One line per certificate with the reason, then `<n> certificate(s) due for renewal`. Checked against the command's parameters.

**The answer as JSON, for a script; read the catalogue from this directory**

```sh
aoex acpc --catalogue /srv/demo/cat list renewals --output json
```

Shows: `--catalogue`, `--output json`. Tested in [`certificate-register`](../../specs/test/cli/wf/certificate-register.yaml).

## Check

### acpc verify badge

**Verify an Open Badges 3.0 credential**

```sh
aoex acpc verify badge /srv/demo/badge.json
```

Result: `VERIFIED` or `NOT VERIFIED`, then the signature, the dates and what the register says. Checked against the command's parameters.

**Read the catalogue from this directory; with the issuer's public key**

```sh
aoex acpc \
  --catalogue /srv/demo/cat verify badge /srv/demo/badge.json \
  --public-key /srv/demo/issuer.pub.pem
```

Shows: `--catalogue`, `--public-key`. Tested in [`certificate-register`](../../specs/test/cli/wf/certificate-register.yaml).

### acpc grade exam

**Grade an answer sheet against the exam paper it names**

```sh
aoex acpc grade exam --answers /srv/demo/answers.yaml
```

Result: The score, passed or failed, and the questions that were wrong. Checked against the command's parameters.

**The answer as JSON, for a script; read the catalogue from this directory**

```sh
aoex acpc --catalogue /srv/demo/cat grade exam --answers /srv/demo/answers.yaml --output json
```

Shows: `--catalogue`, `--output json`. Tested in [`certification-and-exams`](../../specs/test/cli/wf/certification-and-exams.yaml).

**A call that ends with an error**

```sh
aoex acpc --catalogue /srv/demo/cat grade exam --answers /srv/demo/answers.yaml
```

Shows: a call that fails. Result: The text `wrong q1, q2`. Tested in [`certification-and-exams`](../../specs/test/cli/wf/certification-and-exams.yaml).

### acpc exam lab

**Grade a practical exam task like a lab, by running its check command**

```sh
aoex acpc exam lab AOCP-OPR-EXAM ao124-restore-verify
```

Result: Each check of the task with its points, and passed or failed. Checked against the command's parameters.

**The answer as JSON, for a script; run another build of aoex**

```sh
aoex acpc exam lab AOCP-OPR-EXAM opr-backup-verify \
  --aoex /srv/demo/aoex \
  --lab-dir /srv/demo/lab \
  --output json
```

Shows: `--aoex`, `--lab-dir`, `--output json`. Tested in [`certification-and-exams`](../../specs/test/cli/wf/certification-and-exams.yaml).

### acpc check lab

**Grade a lab by running its check command**

```sh
aoex acpc check lab aop121-find-the-run --lab-dir /srv/demo/lab --dry-run true
```

Shows: `--lab-dir`, `--dry-run true`. Result: `--dry-run` prints the command and runs nothing. Tested in [`curriculum-and-labs`](../../specs/test/cli/wf/curriculum-and-labs.yaml).

**The answer as JSON, for a script; run another build of aoex**

```sh
aoex acpc check lab aop121-find-the-run --aoex /srv/demo/aoex --lab-dir /srv/demo/lab --output json
```

Shows: `--aoex`, `--output json`. Tested in [`curriculum-and-labs`](../../specs/test/cli/wf/curriculum-and-labs.yaml).

### acpc check

**Check the catalogue and every reference it makes into the fleet**

```sh
aoex acpc --catalogue /srv/demo/cat check
```

Shows: `--catalogue`. Result: Errors exit 1; warnings are listed. Tested in [`catalogue-check`](../../specs/test/cli/wf/catalogue-check.yaml).

**With a directory of fleet checkouts**

```sh
aoex acpc --catalogue /srv/demo/cat check --fleet-root /srv/demo/fleet
```

Shows: `--fleet-root`. Result: The text `1 certification(s), 1 exam(s), 2 exam question(s); checked 4 source(s), 2 command(s)`. Tested in [`catalogue-check`](../../specs/test/cli/wf/catalogue-check.yaml).

**The answer as JSON, for a script**

```sh
aoex acpc --catalogue /srv/demo/cat check --fleet-root /srv/demo/fleet --output json
```

Shows: `--output json`. Tested in [`catalogue-check`](../../specs/test/cli/wf/catalogue-check.yaml).

## Make & delete

### acpc create certificate

**Issue a certificate on a passed exam**

```sh
aoex acpc \
  --catalogue /srv/demo/cat create certificate \
  --holder ann \
  --partner p1 \
  --certification T-OPR \
  --sheet /srv/demo/opr.yaml \
  --task-passed t1
```

Shows: `--catalogue`, `--holder`, `--partner`, `--certification`, `--sheet`. Result: The certificate with its id and the day it ends. Refused when the exam was not passed. Tested in [`certificate-register`](../../specs/test/cli/wf/certificate-register.yaml).

**See what would happen, and change nothing**

```sh
aoex acpc \
  --catalogue /srv/demo/cat create certificate \
  --holder ann \
  --partner p1 \
  --certification T-OPR \
  --sheet /srv/demo/opr.yaml \
  --task-passed t1 \
  --dry-run true
```

Shows: `--dry-run true`. Result: What it would do; nothing is changed. Tested in [`certificate-register`](../../specs/test/cli/wf/certificate-register.yaml).

**The answer as JSON, for a script**

```sh
aoex acpc create certificate \
  --holder ann \
  --certification T-OPR \
  --sheet /srv/demo/sheet \
  --output json
```

Shows: `--output json`. Checked against the command's parameters.

**A call that ends with an error**

```sh
aoex acpc \
  --catalogue /srv/demo/cat create certificate \
  --holder ann \
  --certification T-OPR \
  --sheet /srv/demo/opr.yaml
```

Shows: a call that fails. Result: The text `t1 not passed`. Tested in [`certificate-register`](../../specs/test/cli/wf/certificate-register.yaml).

### acpc draw exam

**Draw a paper: the questions the seed picks from every pool, with their choices**

```sh
aoex acpc draw exam AOCP-OPR-EXAM --seed 7
```

Result: The questions with their choices, never the answers; the same seed gives the same paper. Checked against the command's parameters.

**The answer as JSON, for a script**

```sh
aoex acpc draw exam AOCP-OPR-EXAM --seed 7 --output json
```

Shows: `--output json`. Tested in [`certification-and-exams`](../../specs/test/cli/wf/certification-and-exams.yaml).

## Move data

### acpc export badge

**Export a certificate as an Open Badges 3.0 credential**

```sh
aoex acpc --catalogue /srv/demo/cat export badge T-OPR-0001 --out /srv/demo/ann.json
```

Shows: `--catalogue`, `--out`. Result: The certificate as an Open Badges 3.0 credential in the file. Tested in [`certificate-register`](../../specs/test/cli/wf/certificate-register.yaml).

## Decide

### acpc revoke certificate

**Revoke a certificate**

```sh
aoex acpc revoke certificate T-OPR-0001 --reason 'planned maintenance'
```

Result: The certificate stays in the register, marked revoked with the day and the reason. Checked against the command's parameters.

**Read the catalogue from this directory**

```sh
aoex acpc --catalogue /srv/demo/cat revoke certificate T-OPR-0001 --reason 'issued in error'
```

Shows: `--catalogue`. Result: The text `revoked T-OPR-0001 of ann`. Tested in [`certificate-register`](../../specs/test/cli/wf/certificate-register.yaml).

## Without an example

- `delete policy`, `get policy`, `set policy`: the same in every family
