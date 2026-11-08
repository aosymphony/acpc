//! `aoex acpc` — AO ACADEMY, PARTNER CERTIFICATION, ON THE COMMAND LINE: the certifications, their exams and practical tasks, the partner tiers and the partner support course.
//! A member product of the academy suite acds (`aoex acds` holds what the
//! members share: the catalogue across them, the learning paths, the one
//! check of everything).
//!
//! The catalogue (specs/catalogs) and the video scripts (specs/video) are
//! compiled into acpc-lib; `--catalogue DIR` reads another copy (a checkout's
//! specs/catalogs while it is being edited). Every verb reads only, except
//! the graders (`lab check`, `exam lab`), which run one
//! read-only aoex command of the family they teach, and the documents
//! (`curriculum outline`, `certification plan`), which write the file their
//! `--out` names.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use acds_lib::document;
use acds_lib::render::{self, Output};
use acds_lib::Catalogue;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "aoex-acpc",
    bin_name = "aoex acpc",
    version,
    about = "AO Platform — the acpc family CLI: AO Academy partner certification — the certifications, their exams and practical tasks, the partner tiers and the partner support course",
    long_about = "The family executor: every `aoex acpc <verb> …` resolves to this binary.\n\n\
        The partner certification of AO Academy as data — the certifications by level (AOCP-OPR operator, AOCP-ADM administrator, AOCP-ADV advanced) with the courses behind them, the partner tiers by certified people, and an exam per certification: a written part drawn from question pools by a seed and graded against a passing score, and a practical part whose tasks an aoex command grades; plus the partner first-level support course AOP121. `aoex acpc check` proves every source and command exists in the fleet."
)]
struct Cli {
    /// Read the catalogue from this directory (laid out like the repo's
    /// specs/catalogs, video scripts in ../video) instead of the one
    /// compiled in.
    #[arg(long, global = true, env = "AO_ACPC_CATALOGUE", value_name = "CATALOGUE")]
    catalogue: Option<PathBuf>,
    #[command(subcommand)]
    command: Top,
}

#[derive(Subcommand)]
enum Top {
    /// The curriculum: courses, modules and lessons.
    Curriculum {
        #[command(subcommand)]
        command: CurriculumCmd,
    },
    /// Check the catalogue and every reference it makes into the fleet.
    ///
    /// THE GATE: check the catalogue (ids, levels, tracks, audiences,
    /// prerequisites — another member's through the fleet, certifications, tiers, exams) and every
    /// reference into the fleet (families, sources and their anchors, lab and exam
    /// commands).
    ///
    /// The fleet is a directory of checkouts with `--fleet-root`
    /// (`<dir>/ao-prot/docs/md/…`), else the installation
    /// (`$AO_HOME/prot/docs/md/…`). Errors exit 1; warnings are listed.
    Check {
        /// A directory of fleet checkouts (`<dir>/ao-*`); empty = the
        /// installed families under $AO_HOME.
        #[arg(long, value_name = "FLEET_ROOT")]
        fleet_root: Option<PathBuf>,
        /// text for a person, json for a program.
        #[arg(long, value_enum, value_name = "OUTPUT", default_value = "text")]
        output: Output,
    },
    /// The labs: what to prepare and do, and the check that grades them.
    Lab {
        #[command(subcommand)]
        command: LabCmd,
    },
    /// The certifications and the partner tiers.
    Certification {
        #[command(subcommand)]
        command: CertificationCmd,
    },
    /// The exams: the outline, a paper drawn by its seed, the grading of an
    /// answer sheet, the grading of a practical task.
    Exam {
        #[command(subcommand)]
        command: ExamCmd,
    },
    /// Write the man pages (`aoex-acpc.1`, `aoex-acpc-<verb>.1`).
    #[command(hide = true)]
    GenMan {
        #[arg(long, default_value = "cli/man")]
        out: PathBuf,
    },
    /// Write the CLI surface spec (specs/run/cli/cli.yaml) from the clap tree.
    #[command(hide = true, name = "gen-specs-cli")]
    GenSpecsCli {
        #[arg(long, default_value = "specs/run/cli/cli.yaml")]
        out: PathBuf,
    },
}

#[derive(Subcommand)]
enum CurriculumCmd {
    /// List the courses by level, or their lessons.
    ///
    /// The courses by level, one line each: code, track, lessons, minutes,
    /// title, audience; `--lessons` lists the lessons instead.
    ///
    /// Filters combine: `--level operator --track protection`;
    /// `--audience partner` keeps what is for partners (a lesson's own
    /// audience, else its course's).
    List {
        /// Only this level.
        #[arg(long, value_name = "LEVEL")]
        level: Option<String>,
        /// Only this track.
        #[arg(long, value_name = "TRACK")]
        track: Option<String>,
        /// Only courses and lessons for this audience.
        #[arg(long, value_name = "AUDIENCE")]
        audience: Option<String>,
        /// List the lessons, not the courses.
        #[arg(long, value_name = "LESSONS")]
        lessons: bool,
        /// text for a person, json for a program.
        #[arg(long, value_enum, value_name = "OUTPUT", default_value = "text")]
        output: Output,
    },
    /// One course (its outline), module or lesson in full: objectives,
    /// families, prerequisites, sources, the lab or the quiz.
    Show {
        /// A course code, a module id or a lesson id.
        #[arg(value_name = "ID")]
        id: String,
        /// text for a person, json for a program.
        #[arg(long, value_enum, value_name = "OUTPUT", default_value = "text")]
        output: Output,
    },
    /// Write a course as a document: its modules and lessons with their
    /// objectives, families and sources, every lab's setup, tasks and
    /// check, every quiz's questions — never an answer.
    ///
    /// The training material of one course as Markdown, for the trainer who
    /// teaches it and the learner who works through it. `--out` writes it
    /// to a file (default: printed).
    Outline {
        /// The course's code (AOP121).
        #[arg(value_name = "COURSE")]
        course: String,
        /// The file to write the document to (its directory is made);
        /// empty = printed.
        #[arg(long = "out", value_name = "OUTPUT_FILE")]
        out: Option<PathBuf>,
        /// text for a person, json for a program.
        #[arg(long, value_enum, value_name = "OUTPUT", default_value = "text")]
        output: Output,
    },
}

#[derive(Subcommand)]
enum LabCmd {
    /// A lab: its setup, tasks and the check that grades it.
    Show {
        /// The lab lesson's id.
        #[arg(value_name = "ID")]
        id: String,
        /// text for a person, json for a program.
        #[arg(long, value_enum, value_name = "OUTPUT", default_value = "text")]
        output: Output,
    },
    /// Grade a lab by running its check command.
    ///
    /// GRADE a lab: run its check command and compare the exit status (and
    /// the output, when the lab expects a text) — pass exits 0, fail 1.
    ///
    /// The command runs through `sh -c` with LAB set to the lab directory
    /// (`--lab-dir`, default $AO_DATA/acpc/labs/<id>); `--aoex` puts that
    /// aoex first on PATH. `--dry-run` prints the command and runs nothing.
    Check {
        /// The lab lesson's id.
        #[arg(value_name = "ID")]
        id: String,
        /// The learner's lab directory (`${LAB}` in the lab's commands).
        #[arg(long, value_name = "LAB_DIR")]
        lab_dir: Option<PathBuf>,
        /// The aoex to grade with (its directory goes first on PATH);
        /// empty = the aoex on PATH.
        #[arg(long, env = "AO_ACPC_AOEX", value_name = "AOEX")]
        aoex: Option<PathBuf>,
        /// Print the command, run nothing.
        #[arg(long, value_name = "DRY_RUN")]
        dry_run: bool,
        /// text for a person, json for a program.
        #[arg(long, value_enum, value_name = "OUTPUT", default_value = "text")]
        output: Output,
    },
}


#[derive(Subcommand)]
enum CertificationCmd {
    /// List the certifications and the partner tiers.
    ///
    /// The certifications (level, exam, courses, validity) and the partner
    /// tiers (the certified people each needs, first-level support).
    List {
        /// text for a person, json for a program.
        #[arg(long, value_enum, value_name = "OUTPUT", default_value = "text")]
        output: Output,
    },
    /// One certification in full: the courses, what is held first, the
    /// exam, the validity and how it is renewed.
    Show {
        /// The certification's id (AOCP-OPR, AOCP-ADM, AOCP-ADV).
        #[arg(value_name = "CERTIFICATION")]
        certification: String,
        /// text for a person, json for a program.
        #[arg(long, value_enum, value_name = "OUTPUT", default_value = "text")]
        output: Output,
    },
    /// Write the certification plan of a certification or a partner tier
    /// as a document.
    ///
    /// The plan of a certification: what is held first, the courses in
    /// order with their lessons and time, the exam's written part (the
    /// questions each pool gives, the time, the passing score) and its
    /// practical tasks with the command that grades each, the validity and
    /// the renewal, the partner tiers it counts for. The plan of a partner
    /// tier (registered, certified, expert): the certified people it needs
    /// and the plan of every certification it counts.
    ///
    /// The courses' titles and times are read from the member that holds
    /// them in the fleet (`--fleet-root`, else the installation); a course
    /// not found there is named by its code. `--out` writes the plan to a
    /// file (default: printed).
    Plan {
        /// A certification (AOCP-OPR, AOCP-ADM, AOCP-ADV) or a partner tier
        /// (registered, certified, expert).
        #[arg(value_name = "CERTIFICATION")]
        certification: String,
        /// A directory of fleet checkouts (`<dir>/ao-*`); empty = the
        /// installed families under $AO_HOME.
        #[arg(long, value_name = "FLEET_ROOT")]
        fleet_root: Option<PathBuf>,
        /// The file to write the document to (its directory is made);
        /// empty = printed.
        #[arg(long = "out", value_name = "OUTPUT_FILE")]
        out: Option<PathBuf>,
        /// text for a person, json for a program.
        #[arg(long, value_enum, value_name = "OUTPUT", default_value = "text")]
        output: Output,
    },
}

#[derive(Subcommand)]
enum ExamCmd {
    /// Show an exam's outline: time, passing score, question pools and
    /// practical tasks.
    ///
    /// An exam's outline: the time, the passing score, how many questions
    /// each pool gives, the practical tasks and their checks — never a
    /// question or an answer.
    Show {
        /// The exam's id (AOCP-OPR-EXAM …).
        #[arg(value_name = "EXAM")]
        exam: String,
        /// text for a person, json for a program.
        #[arg(long, value_enum, value_name = "OUTPUT", default_value = "text")]
        output: Output,
    },
    /// Draw a paper: the questions the seed picks from every pool, with
    /// their choices, never the answers. The same exam and seed give the
    /// same paper, so a paper is named by the two and never stored.
    Draw {
        /// The exam's id.
        #[arg(value_name = "EXAM")]
        exam: String,
        /// The paper's seed (the proctor chooses it).
        #[arg(long, value_name = "SEED")]
        seed: u64,
        /// text for a person, json for a program.
        #[arg(long, value_enum, value_name = "OUTPUT", default_value = "text")]
        output: Output,
    },
    /// Grade an answer sheet against the exam paper it names.
    ///
    /// GRADE an answer sheet — `{exam, seed, answers: {<question id>:
    /// <letter or index>}}` (YAML or JSON) — against the paper it names:
    /// the score, the questions answered wrong or not at all; pass (the
    /// score reaches the passing score) exits 0, fail 1.
    Grade {
        /// The answer sheet.
        #[arg(long, value_name = "ANSWERS")]
        answers: PathBuf,
        /// text for a person, json for a program.
        #[arg(long, value_enum, value_name = "OUTPUT", default_value = "text")]
        output: Output,
    },
    /// Grade a practical exam task like a lab, by running its check command.
    ///
    /// GRADE a practical task of an exam like a lab: its check command with
    /// LAB set to the task's directory (`--lab-dir`, default
    /// $AO_DATA/acpc/exams/<exam>/<task>) — pass exits 0, fail 1.
    Lab {
        /// The exam's id.
        #[arg(value_name = "EXAM")]
        exam: String,
        /// The practical task's id.
        #[arg(value_name = "TASK")]
        task: String,
        /// The candidate's task directory (`${LAB}` in the task's commands).
        #[arg(long, value_name = "LAB_DIR")]
        lab_dir: Option<PathBuf>,
        /// The aoex to grade with (its directory goes first on PATH);
        /// empty = the aoex on PATH.
        #[arg(long, env = "AO_ACPC_AOEX", value_name = "AOEX")]
        aoex: Option<PathBuf>,
        /// Print the command, run nothing.
        #[arg(long, value_name = "DRY_RUN")]
        dry_run: bool,
        /// text for a person, json for a program.
        #[arg(long, value_enum, value_name = "OUTPUT", default_value = "text")]
        output: Output,
    },
}


/// THE FAMILY'S REST API (`aoex acpc serve [--listen ADDR]`, the fleet's
/// REST doctrine, ao-ao docs/md/rest-api.md): the activities of the command
/// spec over HTTP — acpc is not on the shared router, so it answers `serve`
/// itself, before its parser.
fn rest_family() -> command_spec::router::Family {
    command_spec::router::Family {
        name: "acpc",
        env_prefix: "ACPC",
        share_dir: "ao-acpc",
        spec_path: "specs/run/cli/cli.yaml",
        routable_verbs: &[],
        workflow_verbs: &[],
        mode_defaults: &[],
        compiled_verbs: &[],
        restart_verbs: &[],
        idempotent_verbs: &[],
        surface: &[],
        source_wf_dir: Some(concat!(env!("CARGO_MANIFEST_DIR"), "/../specs/run/wf")),
        inline_flag: None,
    }
}

/// `aoex acpc serve …` → the server, else `None` (the parser's turn).
fn serve_if_asked() -> Option<ExitCode> {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.first().map(String::as_str) != Some(command_spec::rest::SERVE_VERB) {
        return None;
    }
    Some(match command_spec::rest::server::serve_main(&rest_family(), &argv[1..], command_spec::rest::server::Options::default()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(1)
        }
    })
}

fn main() -> ExitCode {
    if let Some(code) = serve_if_asked() {
        return code;
    }
    // THE SHARED PARSER (every family binary): the fleet policy (policy set |
    // get, --policy P | none, the default policy), an empty value = not given
    let cli = command_spec::clap_bridge::parse_nested_help::<Cli>();
    match run(cli) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("aoex acpc: {e}");
            ExitCode::from(1)
        }
    }
}

fn run(cli: Cli) -> Result<bool, String> {
    match &cli.command {
        Top::GenMan { out } => return gen_man(out).map(|_| true),
        Top::GenSpecsCli { out } => return gen_specs_cli(out).map(|_| true),
        _ => {}
    }
    let cat = match &cli.catalogue {
        Some(d) => {
            let mut c = Catalogue::load_dir(d)?;
            c.member = Some(acpc_lib::FAMILY.into());
            c
        }
        None => acpc_lib::catalogue(),
    };
    match cli.command {
        Top::Curriculum { command: CurriculumCmd::List { level, track, audience, lessons, output } } => {
            render::list(&cat, level, track, audience, lessons, output)
        }
        Top::Curriculum { command: CurriculumCmd::Show { id, output } } => render::show(&cat, &id, output),
        Top::Curriculum { command: CurriculumCmd::Outline { course, out, output } } => {
            document::curriculum_outline(&cat, &course, out.as_deref(), output)
        }
        Top::Check { fleet_root, output } => render::do_check(&cat, &render::fleet_of(fleet_root.as_deref()), output),
        Top::Lab { command: LabCmd::Show { id, output } } => render::lab_show(&cat, &id, output),
        Top::Lab { command: LabCmd::Check { id, lab_dir, aoex, dry_run, output } } => {
            render::lab_check(&cat, &id, lab_dir, aoex.as_deref(), dry_run, output)
        }
        Top::Certification { command: CertificationCmd::List { output } } => render::certification_list(&cat, output),
        Top::Certification { command: CertificationCmd::Show { certification, output } } => {
            render::certification_show(&cat, &certification, output)
        }
        Top::Certification { command: CertificationCmd::Plan { certification, fleet_root, out, output } } => {
            document::certification_plan(&cat, &certification, &render::fleet_of(fleet_root.as_deref()), out.as_deref(), output)
        }
        Top::Exam { command: ExamCmd::Show { exam, output } } => render::exam_show(&cat, &exam, output),
        Top::Exam { command: ExamCmd::Draw { exam, seed, output } } => render::exam_draw(&cat, &exam, seed, output),
        Top::Exam { command: ExamCmd::Grade { answers, output } } => render::exam_grade(&cat, &answers, output),
        Top::Exam { command: ExamCmd::Lab { exam, task, lab_dir, aoex, dry_run, output } } => {
            render::exam_lab(&cat, &exam, &task, lab_dir, aoex.as_deref(), dry_run, output)
        }
        Top::GenMan { .. } | Top::GenSpecsCli { .. } => unreachable!(),
    }
}

// ── generated artifacts ───────────────────────────────────────────

fn gen_man(out: &Path) -> Result<(), String> {
    use clap::CommandFactory;
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    fn write(cmd: &clap::Command, name: &str, out: &Path) -> Result<(), String> {
        let mut buf = Vec::new();
        clap_mangen::Man::new(cmd.clone().name(name.to_string())).render(&mut buf).map_err(|e| e.to_string())?;
        std::fs::write(out.join(format!("{name}.1")), buf).map_err(|e| e.to_string())?;
        for sub in cmd.get_subcommands().filter(|s| !s.is_hide_set() && s.get_name() != "help") {
            write(sub, &format!("{name}-{}", sub.get_name()), out)?;
        }
        Ok(())
    }
    write(&command_spec::clap_bridge::with_policy(Cli::command(), "acpc"), "aoex-acpc", out)
}

/// Dump the live clap tree into the CLI surface spec via the shared
/// command-spec bridge (the Rust source stays the single definition).
fn gen_specs_cli(out: &Path) -> Result<(), String> {
    use clap::CommandFactory;
    let spec = command_spec::clap_bridge::dump(&Cli::command(), "acpc", "aoex-acpc", false);
    let head = "\
# `acpc` — CLI surface spec: the valid commands at every level (a
# level's children live under its `commands:` wrapper) and every
# parameter (help/type/default/env/possible values).
# Generated by the binary's gen-specs-cli verb from the live clap tree —
# the Rust source stays the single definition. Regenerate after any CLI
# surface change (like gen-man).
";
    let yaml = spec.to_spec_yaml().map_err(|e| format!("serialize CLI spec: {e}"))?;
    let yaml = command_spec::stamp_kind_markers(&yaml, &[], &[]);
    if let Some(parent) = out.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(out, format!("{head}{yaml}")).map_err(|e| format!("write {}: {e}", out.display()))?;
    println!("wrote {}", out.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cli_tree_is_consistent() {
        use clap::CommandFactory;
        Cli::command().debug_assert();
    }

    #[test]
    fn every_course_outline_names_its_lessons() {
        let cat = acpc_lib::catalogue();
        for c in &cat.courses {
            let d = document::course_outline(&cat, c);
            assert!(c.modules.iter().flat_map(|m| &m.lessons).all(|l| d.contains(&format!("### {} — ", l.id))), "{}", c.code);
        }
    }

    #[test]
    fn every_lesson_renders() {
        let cat = acpc_lib::catalogue();
        for (c, m, l) in cat.lessons() {
            assert!(render::lesson_text(c, m, l).contains(&l.id));
        }
    }
}
