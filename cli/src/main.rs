//! `aoex actr` — AO ACADEMY, CUSTOMER TRAINING, ON THE COMMAND LINE: the customer courses (AO101 … AO324), their labs, quizzes and video plans.
//! A member product of the academy suite acds (`aoex acds` holds what the
//! members share: the catalogue across them, the learning paths, the one
//! check of everything).
//!
//! The catalogue (specs/catalogs) and the video scripts (specs/video) are
//! compiled into actr-lib; `--catalogue DIR` reads another copy (a checkout's
//! specs/catalogs while it is being edited). Every verb reads only, except
//! the graders (`check lab`), which run one
//! read-only aoex command of the family they teach, and `build video`, which writes the video into $AO_DATA/actr/video, and the documents (`outline curriculum`), which write the file their `--out` names.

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
    /// List: curricula (the courses or their lessons).
    List {
        #[command(subcommand)]
        command: ListCmd,
    },
    /// Show: curriculum (a course, module or lesson), lab.
    Show {
        #[command(subcommand)]
        command: ShowCmd,
    },
    /// Write a document: curriculum (a course's outline).
    Outline {
        #[command(subcommand)]
        command: OutlineCmd,
    },
    /// Build: video (a video lesson).
    Build {
        #[command(subcommand)]
        command: BuildCmd,
    },
    /// Check the catalogue and every reference it makes into the fleet;
    /// `check lab` grades a lab.
    ///
    /// THE GATE: check the catalogue (ids, levels, tracks, audiences,
    /// prerequisites — another member's through the fleet) and every
    /// reference into the fleet (families, sources and their anchors, lab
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
    /// The videos: the scene plan of a lesson's script.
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
enum CheckCmd {
    /// Grade a lab by running its check command.
    ///
    /// GRADE a lab: run its check command and compare the exit status (and
    /// the output, when the lab expects a text) — pass exits 0, fail 1.
    ///
    /// The command runs through `sh -c` with LAB set to the lab directory
    /// (`--lab-dir`, default $AO_DATA/actr/labs/<id>); `--aoex` puts that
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
enum BuildCmd {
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
    /// shows them), else $AO_DEV_ROOT/tools.
    Video {
        /// One video lesson; absent = --all-pilot's set (one of the two is
        /// given).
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
        Top::Video { command: VideoCmd::Plan { lesson, output } } => render::video_plan(&cat, &lesson, output),
        Top::Build { command: BuildCmd::Video { lesson, all_pilot: _, scenes, output } } => {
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

    /// One call of the compiled command against the compiled-in catalogue.
    fn go(args: &[&str]) -> Result<bool, String> {
        let argv = ["aoex-actr"].iter().chain(args).copied();
        run(Cli::try_parse_from(argv).map_err(|e| e.to_string())?)
    }

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("actr-unit-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    // tests: list curricula
    #[test]
    fn list_curricula_filters_by_known_levels_and_refuses_an_unknown_one() {
        assert_eq!(go(&["list", "curricula", "--output", "json"]), Ok(true));
        assert_eq!(go(&["list", "curricula", "--lessons", "--audience", "sales", "--output", "json"]), Ok(true));
        assert_eq!(go(&["list", "curricula", "--level", "operator"]), Ok(true));
        let e = go(&["list", "curricula", "--level", "no-such-level"]).expect_err("an unknown level is refused");
        assert!(e.contains("no-such-level"), "{e}");
        assert!(go(&["list", "curricula", "--output", "xml"]).is_err());
    }

    // tests: show curriculum
    #[test]
    fn show_curriculum_takes_a_course_or_a_lesson_and_refuses_an_unknown_id() {
        assert_eq!(go(&["show", "curriculum", "AO124"]), Ok(true));
        assert_eq!(go(&["show", "curriculum", "ao124-restore-verify", "--output", "json"]), Ok(true));
        assert_ne!(go(&["show", "curriculum", "AO999"]), Ok(true));
        assert!(go(&["show", "curriculum"]).is_err(), "the id is a must");
    }

    // tests: show lab
    #[test]
    fn show_lab_shows_a_lab_and_refuses_a_lesson_that_is_none() {
        assert_eq!(go(&["show", "lab", "ao124-restore-verify"]), Ok(true));
        let e = go(&["show", "lab", "ao102-prot-intro"]).expect_err("a video lesson is no lab");
        assert!(e.contains("not a lab"), "{e}");
    }

    // tests: outline curriculum
    #[test]
    fn outline_curriculum_writes_the_course_document_and_never_an_answer() {
        let d = scratch("outline");
        let f = d.join("sub/ao124.md");
        assert_eq!(go(&["outline", "curriculum", "AO124", "--out", f.to_str().unwrap()]), Ok(true));
        let doc = std::fs::read_to_string(&f).expect("the document is written, its directory made");
        assert!(doc.contains("AO124") && doc.contains("### ao124-restore-verify — "), "{doc}");
        assert_ne!(go(&["outline", "curriculum", "AO999"]), Ok(true));
        let _ = std::fs::remove_dir_all(&d);
    }

    // tests: check lab
    #[test]
    fn check_lab_dry_run_runs_nothing_and_a_planned_lab_is_refused() {
        let d = scratch("lab");
        let marker = d.join("args");
        assert_eq!(go(&["check", "lab", "ao124-backup-full", "--lab-dir", d.to_str().unwrap(), "--dry-run"]), Ok(true));
        assert!(!marker.exists() && std::fs::read_dir(&d).unwrap().next().is_none(), "a dry run writes nothing");
        let e = go(&["check", "lab", "ao124-restore-vm-k8s", "--dry-run"]).expect_err("a planned lab is not offered");
        assert!(e.contains("planned"), "{e}");
        let _ = std::fs::remove_dir_all(&d);
    }

    // tests: video plan
    #[test]
    fn video_plan_reads_the_scenes_of_a_script_and_refuses_a_lesson_without_one() {
        assert_eq!(go(&["video", "plan", "ao102-prot-intro", "--output", "json"]), Ok(true));
        assert_ne!(go(&["video", "plan", "ao124-restore-verify"]), Ok(true), "a lab has no script");
    }

    // tests: build video
    #[test]
    fn build_video_takes_one_lesson_or_the_pilot_set_never_both() {
        assert!(Cli::try_parse_from(["aoex-actr", "build", "video"]).is_err(), "a lesson or --all-pilot is a must");
        assert!(Cli::try_parse_from(["aoex-actr", "build", "video", "ao102-prot-intro", "--all-pilot"]).is_err());
        let cli = Cli::try_parse_from(["aoex-actr", "build", "video", "ao102-prot-intro", "--scenes", "1,3"]).unwrap();
        let Top::Build { command: BuildCmd::Video { lesson, all_pilot, scenes, .. } } = cli.command else { panic!("not build video") };
        assert_eq!((lesson.as_deref(), all_pilot, scenes.as_deref()), (Some("ao102-prot-intro"), false, Some("1,3")));
        assert!(Cli::try_parse_from(["aoex-actr", "build", "video", "--all-pilot"]).is_ok());
    }

    #[test]
    fn every_lesson_renders() {
        let cat = actr_lib::catalogue();
        for (c, m, l) in cat.lessons() {
            assert!(render::lesson_text(c, m, l).contains(&l.id));
        }
    }
}
