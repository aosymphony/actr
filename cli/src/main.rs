//! `aoex actr` — AO ACADEMY, CUSTOMER TRAINING, ON THE COMMAND LINE: the customer courses (AO101 … AO324), their labs, quizzes and video plans.
//! A member product of the academy suite acds (`aoex acds` holds what the
//! members share: the catalogue across them, the learning paths, the one
//! check of everything).
//!
//! The catalogue (specs/catalogs) and the video scripts (specs/video) are
//! compiled into actr-lib; `--catalogue DIR` reads another copy (a checkout's
//! specs/catalogs while it is being edited). Every verb reads only, except
//! the graders (`lab check`), which run one
//! read-only aoex command of the family they teach, and `video build`, which writes the video into $AO_DATA/actr/video, and the documents (`curriculum outline`), which write the file their `--out` names.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use acds_lib::document;
use acds_lib::render::{self, Output};
use acds_lib::Catalogue;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "aoex-actr",
    bin_name = "aoex actr",
    version,
    about = "AO Platform — the actr family CLI: AO Academy customer training — the customer courses (AO101 … AO324), their labs, quizzes and video plans",
    long_about = "The family executor: every `aoex actr <verb> …` resolves to this binary.\n\n\
        The customer courses of AO Academy as data — levels (introduction, operator, administrator, advanced), courses AO101 … AO324, modules and lessons (video, lab, quiz, reading), each lesson with its objectives, the families it covers and the documents it is built from. A lab is graded by an aoex command; `aoex actr check` proves every source and command exists in the fleet."
)]
struct Cli {
    /// Read the catalogue from this directory (laid out like the repo's
    /// specs/catalogs, video scripts in ../video) instead of the one
    /// compiled in.
    #[arg(long, global = true, env = "AO_ACTR_CATALOGUE", value_name = "CATALOGUE")]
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
    /// prerequisites — another member's through the fleet) and every
    /// reference into the fleet (families, sources and their anchors, lab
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
    /// The videos: the scene plan of a lesson's script; the build.
    Video {
        #[command(subcommand)]
        command: VideoCmd,
    },
    /// Write the man pages (`aoex-actr.1`, `aoex-actr-<verb>.1`).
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
        /// The course's code (AO101).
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
    /// (`--lab-dir`, default $AO_DATA/actr/labs/<id>); `--aoex` puts that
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
        #[arg(long, env = "AO_ACTR_AOEX", value_name = "AOEX")]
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
enum VideoCmd {
    /// Show the scene plan of a video lesson's script.
    ///
    /// The scene plan of a video lesson's script (specs/video/<id>.md):
    /// every scene with its kind (slide, diagram, gui, term), what it shows,
    /// its narration and the estimated length.
    Plan {
        /// The video lesson's id.
        #[arg(value_name = "LESSON")]
        lesson: String,
        /// text for a person, json for a program.
        #[arg(long, value_enum, value_name = "OUTPUT", default_value = "text")]
        output: Output,
    },
    /// Build a video lesson: the video, its subtitles and its poster.
    ///
    /// Build a video lesson: narration, pictures and assembly into
    /// $AO_DATA/actr/video/<lesson>/ — <lesson>.mp4 (1920x1080, H.264 + AAC,
    /// a chapter per scene), <lesson>.srt (the narration with its real
    /// timings) and <lesson>.png (the poster).
    ///
    /// The suite's video pipeline (acds): each scene's narration goes
    /// through piper (the pronunciation map first); a slide or diagram is
    /// drawn from the scene's visual, a term scene types its READ-ONLY aoex
    /// commands and shows their real output, a gui scene takes shots of the
    /// family GUI on this host (no login, nothing submitted) — all by
    /// Playwright's chromium, timed to the sentences; ffmpeg encodes and
    /// joins the scenes. Scratch: $AO_DATA/scratch/actr/video/<lesson>. The
    /// tools: $AO_HOME/config/acds/video.toml (`aoex acds video tools`
    /// shows them), else piper and ffmpeg on PATH and the tools under
    /// $AO_ACDS_TOOLS or $AO_HOME/share/acds/tools.
    Build {
        /// One video lesson.
        #[arg(value_name = "LESSON", required_unless_present = "all_pilot", conflicts_with = "all_pilot")]
        lesson: Option<String>,
        /// Every video lesson that has a script (the pilot set).
        #[arg(long)]
        all_pilot: bool,
        /// Only these scenes (a comma list of numbers) — a quick look at a
        /// scene while it is written; the MP4 then holds only them.
        #[arg(long, value_name = "SCENES")]
        scenes: Option<String>,
        /// text for a person, json for a program.
        #[arg(long, value_enum, value_name = "OUTPUT", default_value = "text")]
        output: Output,
    },
}


/// THE FAMILY'S REST API (`aoex actr serve [--listen ADDR]`, the fleet's
/// REST doctrine, ao-ao docs/md/rest-api.md): the activities of the command
/// spec over HTTP — actr is not on the shared router, so it answers `serve`
/// itself, before its parser.
fn rest_family() -> command_spec::router::Family {
    command_spec::router::Family {
        name: "actr",
        env_prefix: "ACTR",
        share_dir: "ao-actr",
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

/// `aoex actr serve …` → the server, else `None` (the parser's turn).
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
            eprintln!("aoex actr: {e}");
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
            c.member = Some(actr_lib::FAMILY.into());
            c
        }
        None => actr_lib::catalogue(),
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
        Top::Video { command: VideoCmd::Plan { lesson, output } } => render::video_plan(&cat, &lesson, output),
        Top::Video { command: VideoCmd::Build { lesson, all_pilot: _, scenes, output } } => {
            render::video_build(&cat, lesson.as_deref(), scenes.as_deref(), output)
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
    write(&command_spec::clap_bridge::with_policy(Cli::command(), "actr"), "aoex-actr", out)
}

/// Dump the live clap tree into the CLI surface spec via the shared
/// command-spec bridge (the Rust source stays the single definition).
fn gen_specs_cli(out: &Path) -> Result<(), String> {
    use clap::CommandFactory;
    let spec = command_spec::clap_bridge::dump(&Cli::command(), "actr", "aoex-actr", false);
    let head = "\
# `actr` — CLI surface spec: the valid commands at every level (a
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
        let cat = actr_lib::catalogue();
        for c in &cat.courses {
            let d = document::course_outline(&cat, c);
            assert!(c.modules.iter().flat_map(|m| &m.lessons).all(|l| d.contains(&format!("### {} — ", l.id))), "{}", c.code);
        }
    }

    #[test]
    fn every_lesson_renders() {
        let cat = actr_lib::catalogue();
        for (c, m, l) in cat.lessons() {
            assert!(render::lesson_text(c, m, l).contains(&l.id));
        }
    }
}
