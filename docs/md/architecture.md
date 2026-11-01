---
kind: architecture
---

# AO Academy, partner certification — architecture

*How acpc is built: its catalogue compiled into its library, the suite's format, check and renderings.*

| part | what it is |
|---|---|
| `specs/catalogs/` | the catalogue — the data that is the product |
| `acpc-lib` (`lib/`) | the catalogue compiled in by its build script (`acds-embed`), read with the suite's vocabulary (`acds_lib::Catalogue::member`) |
| `aoex-acpc` (`cli/`) | the command: its own clap tree; what it prints is the suite's renderings (`acds_lib::render`) |

- The vocabulary (levels, tracks, audiences, the members' course-code
  prefixes) is the suite's, compiled into `acds-lib`; a course's code must
  carry acpc's prefix (AOP).
- `--catalogue DIR` reads a directory laid out like `specs/catalogs` instead
  of the compiled-in copy (a checkout while it is being written).
- **The check** holds the catalogue to itself and to the fleet. A
  prerequisite or course another member owns (actr's AO101) is looked up in
  that member's catalogue in the fleet — the checkouts with `--fleet-root`,
  else the installation (`$AO_HOME/<member>/specs/catalogs`).
- **Grading** (labs, practical tasks, exam papers) is the suite's: a check command
  runs through `sh -c` with `LAB` set, the chosen aoex first on PATH, and
  passes on its expected exit status and output. A paper is drawn from the pools by a seed and never carries the answers; a sheet is graded against the paper its exam and seed name.

- No family depends on acpc at run time; acpc reads the families' documents
  and CLI surface specs as data.
