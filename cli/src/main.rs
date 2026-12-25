//! `aoex acpc` — AO ACADEMY, PARTNER CERTIFICATION, ON THE COMMAND LINE: the certifications, their exams and practical tasks, the partner tiers and the partner support course.
//! A member product of the academy suite acds (`aoex acds` holds what the
//! members share: the catalogue across them, the learning paths, the one
//! check of everything).
//!
//! The catalogue (specs/catalogs) and the video scripts (specs/video) are
//! compiled into acpc-lib; `--catalogue DIR` reads another copy (a checkout's
//! specs/catalogs while it is being edited). Every verb reads only, except
//! the graders (`check lab`, `exam lab`), which run one
//! read-only aoex command of the family they teach, and the documents
//! (`outline curriculum`, `certification plan`), which write the file their
//! `--out` names.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use acds_lib::document;
use acds_lib::render::{self, Output};
use acds_lib::Catalogue;
use clap::{Parser, Subcommand};

mod items;

mod register;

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
    /// The certificate register's directory; empty =
    /// $AO_DATA/acpc/register.
    #[arg(long, global = true, env = "AO_ACPC_REGISTER", value_name = "REGISTER_DIR")]
    register_dir: Option<PathBuf>,
    #[command(subcommand)]
    command: Top,
}

#[derive(Subcommand)]
enum Top {
    /// List: curricula (the courses or their lessons), certifications.
    List {
        #[command(subcommand)]
        command: ListCmd,
    },
    /// Show: curriculum (a course, module or lesson), lab, certification,
    /// exam.
    Show {
        #[command(subcommand)]
        command: ShowCmd,
    },
    /// Write a document: curriculum (a course's outline).
    Outline {
        #[command(subcommand)]
        command: OutlineCmd,
    },
    /// Check the catalogue and every reference it makes into the fleet;
    /// `check lab` grades a lab.
    ///
    /// THE GATE: check the catalogue (ids, levels, tracks, audiences,
    /// prerequisites — another member's through the fleet, certifications, tiers, exams) and every
    /// reference into the fleet (families, sources and their anchors, lab and exam
    /// commands).
    ///
    /// The fleet is a directory of checkouts with `--fleet-root`
    /// (`<dir>/op/prot/docs/md/…`), else the installation
    /// (`$AO_HOME/prot/docs/md/…`). Errors exit 1; warnings are listed.
    #[command(args_conflicts_with_subcommands = true)]
    Check {
        #[command(subcommand)]
        command: Option<CheckCmd>,
        /// A directory of fleet checkouts (`<dir>/*`); empty = the
        /// installed families under $AO_HOME.
        #[arg(long, value_name = "FLEET_ROOT")]
        fleet_root: Option<PathBuf>,
        /// text for a person, json for a program.
        #[arg(long, value_enum, value_name = "OUTPUT", default_value = "text")]
        output: Output,
    },
    /// Draw: exam (a paper drawn by its seed).
    Draw {
        #[command(subcommand)]
        command: DrawCmd,
    },
    /// Grade: exam (an answer sheet).
    Grade {
        #[command(subcommand)]
        command: GradeCmd,
    },
    /// The certifications: the certification plan.
    Certification {
        #[command(subcommand)]
        command: CertificationCmd,
    },
    /// The exams: the grading of a practical task.
    Exam {
        #[command(subcommand)]
        command: ExamCmd,
    },
    /// Report: items (the statistics of an exam's questions from graded
    /// sheets).
    Report {
        #[command(subcommand)]
        command: ReportCmd,
    },
    /// Create: certificate (issued on a passed exam, a renewal replacing the
    /// last).
    Create {
        #[command(subcommand)]
        command: register::CreateCmd,
    },
    /// Revoke: certificate.
    Revoke {
        #[command(subcommand)]
        command: register::RevokeCmd,
    },
    /// Export: badge (a certificate as an Open Badges 3.0 credential).
    Export {
        #[command(subcommand)]
        command: register::ExportCmd,
    },
    /// Verify: badge (an Open Badges 3.0 credential).
    Verify {
        #[command(subcommand)]
        command: register::VerifyCmd,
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
enum ListCmd {
    /// List the courses by level, or their lessons.
    ///
    /// The courses by level, one line each: code, track, lessons, minutes,
    /// title, audience; `--lessons` lists the lessons instead.
    ///
    /// Filters combine: `--level operator --track protection`;
    /// `--audience partner` keeps what is for partners (a lesson's own
    /// audience, else its course's).
    Curricula {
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
    /// List the certificates of the register.
    ///
    /// One line each: id, certification, holder, partner, issued → valid
    /// until, state (valid, expiring, expired, superseded, revoked). The
    /// filters combine.
    Certificates {
        /// Only this holder's.
        #[arg(long, value_name = "HOLDER")]
        holder: Option<String>,
        /// Only this partner's.
        #[arg(long, value_name = "PARTNER")]
        partner: Option<String>,
        /// Only this certification's.
        #[arg(long, value_name = "CERTIFICATION")]
        certification: Option<String>,
        /// Only those in this state: valid, expiring, expired, superseded,
        /// revoked.
        #[arg(long, value_name = "STATE")]
        state: Option<String>,
        /// text for a person, json for a program.
        #[arg(long, value_enum, value_name = "OUTPUT", default_value = "text")]
        output: Output,
    },
    /// List the certificates due for renewal: expiring, expired, older
    /// release line.
    ///
    /// THE RENEWAL NOTICE: every certificate that expires within the notice
    /// (`--within-days`), has expired without a renewal, or was proven on
    /// an older release line than its exam tests today — with the
    /// certification's recertification rule.
    Renewals {
        /// The notice: days before it expires.
        #[arg(long, value_name = "WITHIN_DAYS", default_value = "60")]
        within_days: i64,
        /// Only this partner's.
        #[arg(long, value_name = "PARTNER")]
        partner: Option<String>,
        /// text for a person, json for a program.
        #[arg(long, value_enum, value_name = "OUTPUT", default_value = "text")]
        output: Output,
    },
    /// List the partners of the register with the tier computed from their
    /// certified people.
    Partners {
        /// text for a person, json for a program.
        #[arg(long, value_enum, value_name = "OUTPUT", default_value = "text")]
        output: Output,
    },
    /// List the certifications and the partner tiers.
    ///
    /// The certifications (level, exam, courses, validity) and the partner
    /// tiers (the certified people each needs, first-level support).
    Certifications {
        /// text for a person, json for a program.
        #[arg(long, value_enum, value_name = "OUTPUT", default_value = "text")]
        output: Output,
    },
}

#[derive(Subcommand)]
enum ShowCmd {
    /// One course (its outline), module or lesson in full: objectives,
    /// families, prerequisites, sources, the lab or the quiz.
    Curriculum {
        /// A course code, a module id or a lesson id.
        #[arg(value_name = "ID")]
        id: String,
        /// text for a person, json for a program.
        #[arg(long, value_enum, value_name = "OUTPUT", default_value = "text")]
        output: Output,
    },
    /// A lab: its setup, tasks and the check that grades it.
    Lab {
        /// The lab lesson's id.
        #[arg(value_name = "ID")]
        id: String,
        /// text for a person, json for a program.
        #[arg(long, value_enum, value_name = "OUTPUT", default_value = "text")]
        output: Output,
    },
    /// One certification in full: the courses, what is held first, the
    /// exam, the validity and how it is renewed.
    Certification {
        /// The certification's id (AOCP-OPR, AOCP-ADM, AOCP-ADV).
        #[arg(value_name = "CERTIFICATION")]
        certification: String,
        /// text for a person, json for a program.
        #[arg(long, value_enum, value_name = "OUTPUT", default_value = "text")]
        output: Output,
    },
    /// One certificate in full: holder, partner, exam, dates, state,
    /// renewal, revocation.
    Certificate {
        /// The certificate's id (AOCP-OPR-0001).
        #[arg(value_name = "CERTIFICATE")]
        certificate: String,
        /// text for a person, json for a program.
        #[arg(long, value_enum, value_name = "OUTPUT", default_value = "text")]
        output: Output,
    },
    /// One partner: the tier computed from its certified people, who
    /// holds what, what the next tier still needs.
    Partner {
        /// The partner's id.
        #[arg(value_name = "PARTNER")]
        partner: String,
        /// text for a person, json for a program.
        #[arg(long, value_enum, value_name = "OUTPUT", default_value = "text")]
        output: Output,
    },
    /// Show an exam's outline: time, passing score, question pools and
    /// practical tasks.
    ///
    /// An exam's outline: the time, the passing score, how many questions
    /// each pool gives, the practical tasks and their checks — never a
    /// question or an answer.
    Exam {
        /// The exam's id (AOCP-OPR-EXAM …).
        #[arg(value_name = "EXAM")]
        exam: String,
        /// text for a person, json for a program.
        #[arg(long, value_enum, value_name = "OUTPUT", default_value = "text")]
        output: Output,
    },
}

#[derive(Subcommand)]
enum OutlineCmd {
    /// Write a course as a document: its modules and lessons with their
    /// objectives, families and sources, every lab's setup, tasks and
    /// check, every quiz's questions — never an answer.
    ///
    /// The training material of one course as Markdown, for the trainer who
    /// teaches it and the learner who works through it. `--out` writes it
    /// to a file (default: printed).
    Curriculum {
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
enum CheckCmd {
    /// Grade a lab by running its check command.
    ///
    /// GRADE a lab: run its check command and compare the exit status (and
    /// the output, when the lab expects a text) — pass exits 0, fail 1.
    ///
    /// The command runs through `sh -c` with LAB set to the lab directory
    /// (`--lab-dir`, default $AO_DATA/acpc/labs/<id>); `--aoex` puts that
    /// aoex first on PATH. `--dry-run` prints the command and runs nothing.
    Lab {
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
enum DrawCmd {
    /// Draw a paper: the questions the seed picks from every pool, with
    /// their choices, never the answers. The same exam and seed give the
    /// same paper, so a paper is named by the two and never stored.
    Exam {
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
}

#[derive(Subcommand)]
enum GradeCmd {
    /// Grade an answer sheet against the exam paper it names.
    ///
    /// GRADE an answer sheet — `{exam, seed, answers: {<question id>:
    /// <letter or index>}}` (YAML or JSON) — against the paper it names:
    /// the score, the questions answered wrong or not at all; pass (the
    /// score reaches the passing score) exits 0, fail 1.
    Exam {
        /// The answer sheet.
        #[arg(long, value_name = "ANSWERS")]
        answers: PathBuf,
        /// text for a person, json for a program.
        #[arg(long, value_enum, value_name = "OUTPUT", default_value = "text")]
        output: Output,
    },
}

#[derive(Subcommand)]
enum ReportCmd {
    /// Report the item statistics of an exam from its answer sheets.
    ///
    /// ITEM STATISTICS: every answer sheet of the exam in `--sheets` is
    /// graded against the paper its seed draws; per question the times
    /// drawn, the difficulty (the share answered right), the
    /// discrimination (best 27 % of sheets minus weakest 27 %) and the
    /// flags of an item review (too easy, too hard, not discriminating,
    /// never drawn); per pool the questions, the draws and the mean
    /// difficulty. Reads only.
    Items {
        /// The exam's id (AOCP-OPR-EXAM …).
        #[arg(value_name = "EXAM")]
        exam: String,
        /// The directory of graded answer sheets (`{exam, seed, answers}`,
        /// YAML or JSON).
        #[arg(long, value_name = "SHEETS")]
        sheets: PathBuf,
        /// text for a person, json for a program.
        #[arg(long, value_enum, value_name = "OUTPUT", default_value = "text")]
        output: Output,
    },
}

#[derive(Subcommand)]
enum CertificationCmd {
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
        /// A directory of fleet checkouts (`<dir>/*`); empty = the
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

fn main() -> ExitCode {
    // the release this binary was built from: `--version`, `info`, the GUI
    command_spec::release_main!();
    // THE SHARED PARSER (every family binary): the fleet policy (set policy |
    // get policy, --policy P | none, the default policy), an empty value = not given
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
    let reg = register::dir(cli.register_dir.as_deref());
    match cli.command {
        Top::List { command: ListCmd::Curricula { level, track, audience, lessons, output } } => {
            render::list(&cat, level, track, audience, lessons, output)
        }
        Top::Show { command: ShowCmd::Curriculum { id, output } } => render::show(&cat, &id, output),
        Top::Outline { command: OutlineCmd::Curriculum { course, out, output } } => {
            document::curriculum_outline(&cat, &course, out.as_deref(), output)
        }
        Top::Check { command: None, fleet_root, output } => render::do_check(&cat, &render::fleet_of(fleet_root.as_deref()), output),
        Top::Show { command: ShowCmd::Lab { id, output } } => render::lab_show(&cat, &id, output),
        Top::Check { command: Some(CheckCmd::Lab { id, lab_dir, aoex, dry_run, output }), .. } => {
            render::lab_check(&cat, &id, lab_dir, aoex.as_deref(), dry_run, output)
        }
        Top::List { command: ListCmd::Certifications { output } } => render::certification_list(&cat, output),
        Top::Show { command: ShowCmd::Certification { certification, output } } => {
            render::certification_show(&cat, &certification, output)
        }
        Top::Certification { command: CertificationCmd::Plan { certification, fleet_root, out, output } } => {
            document::certification_plan(&cat, &certification, &render::fleet_of(fleet_root.as_deref()), out.as_deref(), output)
        }
        Top::Show { command: ShowCmd::Exam { exam, output } } => render::exam_show(&cat, &exam, output),
        Top::Draw { command: DrawCmd::Exam { exam, seed, output } } => render::exam_draw(&cat, &exam, seed, output),
        Top::Grade { command: GradeCmd::Exam { answers, output } } => render::exam_grade(&cat, &answers, output),
        Top::Exam { command: ExamCmd::Lab { exam, task, lab_dir, aoex, dry_run, output } } => {
            render::exam_lab(&cat, &exam, &task, lab_dir, aoex.as_deref(), dry_run, output)
        }
        Top::Report { command: ReportCmd::Items { exam, sheets, output } } => items::report_items(&cat, &exam, &sheets, output),
        Top::Create { command: register::CreateCmd::Certificate { holder, certification, sheet, task_passed, partner, issued, dry_run, output } } => {
            register::create_certificate(&cat, &reg, &holder, &certification, &sheet, task_passed, partner, issued, dry_run, output)
        }
        Top::Revoke { command: register::RevokeCmd::Certificate { certificate, reason, dry_run, output } } => {
            register::revoke_certificate(&reg, &certificate, &reason, dry_run, output)
        }
        Top::List { command: ListCmd::Certificates { holder, partner, certification, state, output } } => {
            register::list_certificates(&reg, holder.as_deref(), partner.as_deref(), certification.as_deref(), state.as_deref(), output)
        }
        Top::Show { command: ShowCmd::Certificate { certificate, output } } => register::show_certificate(&reg, &certificate, output),
        Top::List { command: ListCmd::Renewals { within_days, partner, output } } => register::list_renewals(&cat, &reg, within_days, partner.as_deref(), output),
        Top::List { command: ListCmd::Partners { output } } => register::list_partners(&cat, &reg, output),
        Top::Show { command: ShowCmd::Partner { partner, output } } => register::show_partner(&cat, &reg, &partner, output),
        Top::Export { command: register::ExportCmd::Badge { certificate, key, issuer_id, issuer_name, out } } => {
            register::export_badge(&cat, &reg, &certificate, key.as_deref(), acds_lib::badge::Issuer { id: issuer_id, name: issuer_name }, out.as_deref())
        }
        Top::Verify { command: register::VerifyCmd::Badge { badge, public_key, output } } => register::verify_badge(&reg, &badge, public_key.as_deref(), output),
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

    /// One call of the compiled command against the compiled-in catalogue.
    fn go(args: &[&str]) -> Result<bool, String> {
        let argv = ["aoex-acpc"].iter().chain(args).copied();
        run(Cli::try_parse_from(argv).map_err(|e| e.to_string())?)
    }

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("acpc-unit-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    // tests: list curricula
    #[test]
    fn list_curricula_lists_the_partner_course_and_refuses_an_unknown_level() {
        assert_eq!(go(&["list", "curricula", "--output", "json"]), Ok(true));
        assert_eq!(go(&["list", "curricula", "--lessons", "--level", "operator", "--audience", "partner"]), Ok(true));
        let e = go(&["list", "curricula", "--level", "no-such-level"]).expect_err("an unknown level is refused");
        assert!(e.contains("no-such-level"), "{e}");
        let cat = acpc_lib::catalogue();
        assert!(cat.courses.iter().any(|c| c.code == "AOP121"));
    }

    // tests: show curriculum
    #[test]
    fn show_curriculum_takes_a_course_or_a_lesson_and_refuses_an_unknown_id() {
        assert_eq!(go(&["show", "curriculum", "AOP121"]), Ok(true));
        assert_eq!(go(&["show", "curriculum", "aop121-find-the-run", "--output", "json"]), Ok(true));
        assert_ne!(go(&["show", "curriculum", "AOP999"]), Ok(true));
        assert!(go(&["show", "curriculum"]).is_err(), "the id is a must");
    }

    // tests: show lab
    #[test]
    fn show_lab_shows_a_lab_and_refuses_a_lesson_that_is_none() {
        assert_eq!(go(&["show", "lab", "aop121-find-the-run"]), Ok(true));
        let e = go(&["show", "lab", "aop121-the-facts"]).expect_err("a reading is no lab");
        assert!(e.contains("not a lab"), "{e}");
    }

    // tests: outline curriculum
    #[test]
    fn outline_curriculum_writes_the_course_document() {
        let d = scratch("outline");
        let f = d.join("sub/aop121.md");
        assert_eq!(go(&["outline", "curriculum", "AOP121", "--out", f.to_str().unwrap()]), Ok(true));
        let doc = std::fs::read_to_string(&f).expect("the document is written, its directory made");
        assert!(doc.starts_with("# AOP121 — ") && doc.contains("### aop121-find-the-run — "), "{doc}");
        assert_ne!(go(&["outline", "curriculum", "AOP999"]), Ok(true));
        let _ = std::fs::remove_dir_all(&d);
    }

    // tests: check lab
    #[test]
    fn check_lab_dry_run_runs_nothing_and_a_reading_is_refused() {
        let d = scratch("lab");
        assert_eq!(go(&["check", "lab", "aop121-find-the-run", "--lab-dir", d.to_str().unwrap(), "--dry-run"]), Ok(true));
        assert!(std::fs::read_dir(&d).unwrap().next().is_none(), "a dry run writes nothing");
        let e = go(&["check", "lab", "aop121-the-facts", "--dry-run"]).expect_err("a reading is no lab");
        assert!(e.contains("not a lab"), "{e}");
        let _ = std::fs::remove_dir_all(&d);
    }

    // tests: list certifications
    #[test]
    fn list_certifications_lists_the_three_levels_in_order() {
        assert_eq!(go(&["list", "certifications", "--output", "json"]), Ok(true));
        let cat = acpc_lib::catalogue();
        let ids: Vec<&str> = cat.certifications.iter().flat_map(|c| &c.certifications).map(|c| c.id.as_str()).collect();
        assert_eq!(ids, ["AOCP-OPR", "AOCP-ADM", "AOCP-ADV"]);
    }

    // tests: show certification
    #[test]
    fn show_certification_shows_one_and_refuses_an_unknown_id() {
        assert_eq!(go(&["show", "certification", "AOCP-ADM"]), Ok(true));
        assert_ne!(go(&["show", "certification", "NO-SUCH-CERT"]), Ok(true));
    }

    // tests: certification plan
    #[test]
    fn certification_plan_writes_the_plan_with_its_courses_and_exam() {
        let d = scratch("plan");
        let f = d.join("opr.md");
        assert_eq!(go(&["certification", "plan", "AOCP-OPR", "--out", f.to_str().unwrap()]), Ok(true));
        let doc = std::fs::read_to_string(&f).unwrap();
        assert!(doc.starts_with("# Certification plan — AOCP-OPR"), "{doc}");
        assert!(doc.contains("\n- AOP121") && doc.contains("AOCP-OPR-EXAM"), "{doc}");
        assert_ne!(go(&["certification", "plan", "NO-SUCH-CERT"]), Ok(true));
        let _ = std::fs::remove_dir_all(&d);
    }

    // tests: show exam
    #[test]
    fn show_exam_shows_the_outline_and_refuses_an_unknown_exam() {
        assert_eq!(go(&["show", "exam", "AOCP-OPR-EXAM", "--output", "json"]), Ok(true));
        assert_ne!(go(&["show", "exam", "NO-SUCH-EXAM"]), Ok(true));
    }

    // tests: draw exam
    #[test]
    fn draw_exam_takes_a_seed_and_refuses_an_unknown_exam() {
        assert_eq!(go(&["draw", "exam", "AOCP-OPR-EXAM", "--seed", "7", "--output", "json"]), Ok(true));
        assert!(go(&["draw", "exam", "AOCP-OPR-EXAM", "--seed", "seven"]).is_err(), "the seed is a number");
        assert_ne!(go(&["draw", "exam", "NO-SUCH-EXAM", "--seed", "7"]), Ok(true));
    }

    // tests: grade exam
    #[test]
    fn grade_exam_passes_a_right_sheet_and_fails_a_wrong_one() {
        let d = scratch("grade");
        let cat = d.join("cat");
        std::fs::create_dir_all(cat.join("certification/exams")).unwrap();
        std::fs::write(
            cat.join("certification/certifications.yaml"),
            "tiers: []\ncertifications:\n- {id: T-CERT, title: T, level: operator, description: d, courses: [AOP121], exam: T-EXAM, validity-months: 12, recertification: r}\n",
        )
        .unwrap();
        std::fs::write(
            cat.join("certification/exams/T-EXAM.yaml"),
            "id: T-EXAM\ncertification: T-CERT\ntitle: T\nminutes: 10\npassing-score: 50\ndraws: [{pool: p, questions: 2}]\npools:\n- id: p\n  title: P\n  questions:\n  - {id: q1, q: a, choices: [x, y], answer: 0, explain: e, source: ao-ao/README.md}\n  - {id: q2, q: b, choices: [x, y], answer: 1, explain: e, source: ao-ao/README.md}\npractical: []\n",
        )
        .unwrap();
        std::fs::write(d.join("right.yaml"), "exam: T-EXAM\nseed: 1\nanswers: {q1: a, q2: b}\n").unwrap();
        std::fs::write(d.join("wrong.yaml"), "exam: T-EXAM\nseed: 1\nanswers: {q1: b, q2: a}\n").unwrap();
        let (c, right, wrong) = (cat.to_str().unwrap(), d.join("right.yaml"), d.join("wrong.yaml"));
        assert_eq!(go(&["--catalogue", c, "grade", "exam", "--answers", right.to_str().unwrap(), "--output", "json"]), Ok(true));
        assert_eq!(go(&["--catalogue", c, "grade", "exam", "--answers", wrong.to_str().unwrap()]), Ok(false));
        assert!(go(&["--catalogue", c, "grade", "exam", "--answers", d.join("none.yaml").to_str().unwrap()]).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    // tests: exam lab
    #[test]
    fn exam_lab_dry_run_runs_nothing_and_refuses_an_unknown_task() {
        let d = scratch("examlab");
        assert_eq!(go(&["exam", "lab", "AOCP-OPR-EXAM", "opr-backup-verify", "--lab-dir", d.to_str().unwrap(), "--dry-run"]), Ok(true));
        assert!(std::fs::read_dir(&d).unwrap().next().is_none(), "a dry run writes nothing");
        assert_ne!(go(&["exam", "lab", "AOCP-OPR-EXAM", "no-such-task", "--dry-run"]), Ok(true));
        let _ = std::fs::remove_dir_all(&d);
    }

    // tests: report items
    #[test]
    fn report_items_grades_every_sheet_and_flags_the_items() {
        let d = scratch("items");
        let cat = acpc_lib::catalogue();
        let ex = cat.exam("AOCP-OPR-EXAM").unwrap();
        // 20 sheets: the first 10 answer everything right, the others only the
        // first question of their paper
        for seed in 0..20u64 {
            let paper = acds_lib::exam::draw(ex, seed).unwrap();
            let answers: serde_json::Map<String, serde_json::Value> = paper
                .questions
                .iter()
                .enumerate()
                .map(|(i, q)| {
                    let a = ex.pools.iter().flat_map(|p| &p.questions).find(|x| x.id == q.id).unwrap().answer;
                    let right = seed < 10 || i == 0;
                    (q.id.clone(), serde_json::json!(if right { a } else { (a + 1) % q.choices.len() }))
                })
                .collect();
            std::fs::write(d.join(format!("s{seed}.json")), serde_json::json!({"exam": "AOCP-OPR-EXAM", "seed": seed, "answers": answers}).to_string()).unwrap();
        }
        std::fs::write(d.join("other.yaml"), "exam: AOCP-ADM-EXAM\nseed: 1\nanswers: {}\n").unwrap();
        std::fs::write(d.join("junk.json"), "[1, 2]").unwrap();
        let r = items::analyse(&cat, "AOCP-OPR-EXAM", &d).unwrap();
        assert_eq!((r.sheets, r.passed), (20, 10));
        assert_eq!(r.skipped.len(), 2, "{:?}", r.skipped);
        let drawn: usize = r.items.iter().map(|i| i.drawn).sum();
        assert_eq!(drawn, 20 * acds_lib::exam::draw(ex, 0).unwrap().questions.len(), "every drawn question is counted once");
        assert!(r.items.iter().filter(|i| i.drawn > 0).all(|i| i.difficulty.is_some()));
        assert!(r.items.iter().any(|i| i.discrimination.is_some_and(|d| d > 0.5)), "the strong sheets answer right, the weak ones wrong");
        assert_eq!(r.pools.len(), ex.pools.len());
        assert_eq!(go(&["report", "items", "AOCP-OPR-EXAM", "--sheets", d.to_str().unwrap(), "--output", "json"]), Ok(true));
        assert_eq!(go(&["report", "items", "AOCP-OPR-EXAM", "--sheets", d.to_str().unwrap()]), Ok(true));
        assert!(go(&["report", "items", "NO-SUCH-EXAM", "--sheets", d.to_str().unwrap()]).is_err());
        assert!(go(&["report", "items", "AOCP-OPR-EXAM", "--sheets", d.join("none").to_str().unwrap()]).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    // ── the certificate register ──────────────────────────────────

    /// A right answer sheet of an exam for a seed, written to `dir`.
    fn right_sheet(dir: &Path, exam_id: &str, seed: u64, right: bool) -> PathBuf {
        let cat = acpc_lib::catalogue();
        let ex = cat.exam(exam_id).unwrap();
        let paper = acds_lib::exam::draw(ex, seed).unwrap();
        let answers: serde_json::Map<String, serde_json::Value> = paper
            .questions
            .iter()
            .map(|q| {
                let a = ex.pools.iter().flat_map(|p| &p.questions).find(|x| x.id == q.id).unwrap().answer;
                (q.id.clone(), serde_json::json!(if right { a } else { (a + 1) % q.choices.len() }))
            })
            .collect();
        let f = dir.join(format!("{exam_id}-{seed}-{right}.json"));
        std::fs::write(&f, serde_json::json!({"exam": exam_id, "seed": seed, "answers": answers}).to_string()).unwrap();
        f
    }

    fn tasks_of(exam_id: &str) -> Vec<String> {
        acpc_lib::catalogue().exam(exam_id).unwrap().practical.iter().map(|t| t.id.clone()).collect()
    }

    fn issue(reg: &Path, d: &Path, holder: &str, partner: &str, cert: &str, exam_id: &str, issued: &str, dry: bool) -> Result<bool, String> {
        let sheet = right_sheet(d, exam_id, 11, true);
        let mut a: Vec<String> = ["--register-dir", reg.to_str().unwrap(), "create", "certificate", "--holder", holder, "--certification", cert, "--sheet", sheet.to_str().unwrap(), "--partner", partner, "--issued", issued]
            .iter()
            .map(|s| s.to_string())
            .collect();
        for t in tasks_of(exam_id) {
            a.push("--task-passed".into());
            a.push(t);
        }
        if dry {
            a.push("--dry-run".into());
        }
        go(&a.iter().map(String::as_str).collect::<Vec<_>>())
    }

    // tests: create certificate, revoke certificate, list certificates, show certificate
    #[test]
    fn a_certificate_is_issued_on_a_passed_exam_renewed_and_revoked() {
        let d = scratch("register");
        let reg = d.join("register");
        let r = reg.to_str().unwrap();
        let today = acds_lib::register::today().to_string();
        assert_eq!(issue(&reg, &d, "ann", "p1", "AOCP-OPR", "AOCP-OPR-EXAM", &today, true), Ok(true));
        assert!(!reg.join("certificates.json").exists(), "a dry run issues nothing");
        // a failed sheet, a missing task, a missing prerequisite: refused
        let wrong = right_sheet(&d, "AOCP-OPR-EXAM", 11, false);
        let e = go(&["--register-dir", r, "create", "certificate", "--holder", "ann", "--certification", "AOCP-OPR", "--sheet", wrong.to_str().unwrap()]).unwrap_err();
        assert!(e.contains("no certificate"), "{e}");
        let right = right_sheet(&d, "AOCP-OPR-EXAM", 11, true);
        let e = go(&["--register-dir", r, "create", "certificate", "--holder", "ann", "--certification", "AOCP-OPR", "--sheet", right.to_str().unwrap()]).unwrap_err();
        assert!(e.contains("not passed"), "{e}");
        let e = issue(&reg, &d, "ann", "p1", "AOCP-ADM", "AOCP-ADM-EXAM", &today, false).unwrap_err();
        assert!(e.contains("requires AOCP-OPR"), "{e}");
        assert_eq!(issue(&reg, &d, "ann", "p1", "AOCP-OPR", "AOCP-OPR-EXAM", &today, false), Ok(true));
        assert_eq!(issue(&reg, &d, "ann", "p1", "AOCP-ADM", "AOCP-ADM-EXAM", &today, false), Ok(true));
        // the renewal replaces the last one
        assert_eq!(issue(&reg, &d, "ann", "p1", "AOCP-OPR", "AOCP-OPR-EXAM", &today, false), Ok(true));
        let rg = acds_lib::register::load(&reg).unwrap();
        assert_eq!(rg.certificates.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["AOCP-OPR-0001", "AOCP-ADM-0001", "AOCP-OPR-0002"]);
        assert_eq!(rg.get("AOCP-OPR-0001").unwrap().renewed_by.as_deref(), Some("AOCP-OPR-0002"));
        assert_eq!(rg.get("AOCP-OPR-0002").unwrap().renews.as_deref(), Some("AOCP-OPR-0001"));
        assert!(rg.get("AOCP-OPR-0002").unwrap().release_line.is_some(), "the exam's release line is carried");
        assert_eq!(go(&["--register-dir", r, "list", "certificates", "--state", "valid", "--output", "json"]), Ok(true));
        assert!(go(&["--register-dir", r, "list", "certificates", "--state", "lost"]).is_err());
        assert_eq!(go(&["--register-dir", r, "show", "certificate", "AOCP-OPR-0002"]), Ok(true));
        assert!(go(&["--register-dir", r, "show", "certificate", "AOCP-OPR-0099"]).is_err());
        assert_eq!(go(&["--register-dir", r, "revoke", "certificate", "AOCP-ADM-0001", "--reason", "issued in error", "--dry-run"]), Ok(true));
        assert!(acds_lib::register::load(&reg).unwrap().get("AOCP-ADM-0001").unwrap().revoked.is_none(), "a dry run revokes nothing");
        assert_eq!(go(&["--register-dir", r, "revoke", "certificate", "AOCP-ADM-0001", "--reason", "issued in error"]), Ok(true));
        assert!(go(&["--register-dir", r, "revoke", "certificate", "AOCP-ADM-0001", "--reason", "again"]).unwrap_err().contains("already"));
        let _ = std::fs::remove_dir_all(&d);
    }

    // tests: list partners, show partner, list renewals
    #[test]
    fn the_tier_is_computed_and_renewals_are_listed() {
        let d = scratch("tier");
        let reg = d.join("register");
        let r = reg.to_str().unwrap();
        let today = acds_lib::register::today();
        let old = (today - chrono::Duration::days(700)).to_string();
        let now = today.to_string();
        issue(&reg, &d, "ann", "p1", "AOCP-OPR", "AOCP-OPR-EXAM", &now, false).unwrap();
        issue(&reg, &d, "bob", "p1", "AOCP-OPR", "AOCP-OPR-EXAM", &old, false).unwrap();
        assert_eq!(go(&["--register-dir", r, "list", "partners", "--output", "json"]), Ok(true));
        assert_eq!(go(&["--register-dir", r, "show", "partner", "p1"]), Ok(true));
        assert!(go(&["--register-dir", r, "show", "partner", "p9"]).is_err());
        let rg = acds_lib::register::load(&reg).unwrap();
        let cat = acpc_lib::catalogue();
        let t = acds_lib::register::tier("p1", &rg, cat.certifications.as_ref().unwrap(), today);
        assert_eq!(t.people["AOCP-OPR"].len(), 2, "bob's certificate expires in about a month and still holds");
        assert_eq!(go(&["--register-dir", r, "list", "renewals", "--output", "json"]), Ok(true));
        let ann = rg.get("AOCP-OPR-0001").unwrap();
        let bob = rg.get("AOCP-OPR-0002").unwrap();
        assert!(due(&cat, bob, today).is_some_and(|w| w.starts_with("expires in")), "bob is due");
        assert!(due(&cat, ann, today).is_none(), "ann is not");
        let mut older = ann.clone();
        older.release_line = Some("v0.9".into());
        assert!(due(&cat, &older, today).is_some_and(|w| w.contains("proven on v0.9")), "an older release line is due");
        let _ = std::fs::remove_dir_all(&d);
    }

    fn due(cat: &Catalogue, c: &acds_lib::register::Certificate, today: chrono::NaiveDate) -> Option<String> {
        register::due(cat, c, today, 60)
    }

    fn ed25519_pems() -> (String, String) {
        use base64::Engine;
        use ring::signature::KeyPair;
        let rng = ring::rand::SystemRandom::new();
        let pkcs8 = ring::signature::Ed25519KeyPair::generate_pkcs8(&rng).unwrap();
        let kp = ring::signature::Ed25519KeyPair::from_pkcs8(pkcs8.as_ref()).unwrap();
        let mut spki = vec![0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00];
        spki.extend_from_slice(kp.public_key().as_ref());
        let b = base64::engine::general_purpose::STANDARD;
        (
            format!("-----BEGIN PRIVATE KEY-----\n{}\n-----END PRIVATE KEY-----\n", b.encode(pkcs8.as_ref())),
            format!("-----BEGIN PUBLIC KEY-----\n{}\n-----END PUBLIC KEY-----\n", b.encode(&spki)),
        )
    }

    // tests: export badge, verify badge
    #[test]
    fn a_certificate_is_exported_as_a_signed_badge_and_verified() {
        let d = scratch("badge");
        let reg = d.join("register");
        let r = reg.to_str().unwrap();
        issue(&reg, &d, "ann", "p1", "AOCP-OPR", "AOCP-OPR-EXAM", &acds_lib::register::today().to_string(), false).unwrap();
        let (private, public) = ed25519_pems();
        std::fs::write(d.join("issuer.pem"), private).unwrap();
        std::fs::write(d.join("issuer.pub.pem"), public).unwrap();
        let (jwt, json, key, pubk) = (d.join("out/ann.jwt"), d.join("ann.json"), format!("file:{}", d.join("issuer.pem").display()), d.join("issuer.pub.pem"));
        assert_eq!(go(&["--register-dir", r, "export", "badge", "AOCP-OPR-0001", "--out", json.to_str().unwrap()]), Ok(true));
        let vc: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&json).unwrap()).unwrap();
        assert_eq!(vc["type"][1], "OpenBadgeCredential");
        assert_eq!(go(&["--register-dir", r, "export", "badge", "AOCP-OPR-0001", "--key", &key, "--out", jwt.to_str().unwrap()]), Ok(true));
        assert_eq!(go(&["--register-dir", r, "verify", "badge", jwt.to_str().unwrap(), "--public-key", pubk.to_str().unwrap()]), Ok(true));
        assert_eq!(go(&["--register-dir", r, "verify", "badge", json.to_str().unwrap()]), Ok(false), "unsigned is never verified");
        let e = go(&["--register-dir", r, "export", "badge", "AOCP-OPR-0001", "--key", "openbao:transit/acpc-badges"]).unwrap_err();
        assert!(e.contains("USER"), "{e}");
        go(&["--register-dir", r, "revoke", "certificate", "AOCP-OPR-0001", "--reason", "r"]).unwrap();
        assert_eq!(go(&["--register-dir", r, "verify", "badge", jwt.to_str().unwrap(), "--public-key", pubk.to_str().unwrap()]), Ok(false), "revoked fails");
        assert!(go(&["--register-dir", r, "export", "badge", "AOCP-OPR-0001"]).unwrap_err().contains("revoked"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn every_lesson_renders() {
        let cat = acpc_lib::catalogue();
        for (c, m, l) in cat.lessons() {
            assert!(render::lesson_text(c, m, l).contains(&l.id));
        }
    }
}
