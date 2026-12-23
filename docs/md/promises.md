---
kind: analysis
topic: promises
area: common
---

# AO Academy Customer Training — the promise ledger

Every value, proposition and maxim of the actr manifesto, held against the code and the catalogue.

| no | promise | state | evidence | the work that keeps it |
|---|---|---|---|---|
| V1 | **Doing the work** over watching it done | kept | 38 lab lessons in `specs/catalogs/curriculum/courses/*.yaml`, each graded by `aoex actr check lab` (`acds/lib/src/lab.rs: fn grade`); scenario `specs/test/cli/wf/lab-grading.yaml` | — |
| V2 | **Objectives that can be checked** over topics that can be listed | partly kept | every lesson must state objectives (`acds/lib/src/check.rs: fn check_catalogue`, "a lesson has learning objectives"); labs and quizzes check theirs (`acds/lib/src/lab.rs: fn grade`); the objectives of the 51 reading and 30 video lessons have no check of their own | a quiz question or lab check tied to each objective of a reading or video lesson, refused by the check when missing |
| V3 | **The family's own documents** over a retelling of them | kept | every lesson names its sources and the check resolves each source and anchor in the fleet (`acds/lib/src/check.rs: fn check`, `acds/lib/src/fleet.rs: fn check_source`); test `the_embedded_catalogue_checks_clean_against_the_fleet` (`lib/src/tests.rs`) | — |
| V4 | **A level reached** over hours attended | partly kept | courses are placed on levels and the code band is enforced (`acds/specs/catalogs/curriculum/vocabulary.yaml`; test `a_course_code_outside_its_level_band_is_refused` in `acds/lib/src/tests.rs`); labs are graded pass or fail; but no learner's graded labs are recorded, so no level reached is ever stated | a learner record: graded labs and quizzes per learner, and the level a learner has reached from them |
| 1 | A course exists to make an operator able to do a job with AO. | kept | every course has an audience and objectives checked by `acds/lib/src/check.rs: fn check_catalogue`; the operator courses (AO121 … AO124) end in labs on a live estate (e.g. `specs/catalogs/curriculum/courses/AO124.yaml`: backup, restore, verify) | — |
| 1.1 | Every lesson states what the learner can do after it. | kept | `acds/lib/src/check.rs: fn check_catalogue` refuses a lesson without objectives ("a lesson has learning objectives"); test `the_embedded_catalogue_parses_and_checks_clean_alone` (`lib/src/tests.rs`) | — |
| 2 | Every lab runs on AO itself. | kept | a lab's tasks and check are `aoex` commands run on the learner's estate (`acds/lib/src/lab.rs: fn grade`, the chosen `aoex` first on PATH) | — |
| 2.1 | Its setup, its tasks and its check are written down with the lesson. | kept | `acds/lib/src/check.rs: fn check_catalogue` refuses a lab lesson without `lab:` (setup, tasks, check) and a lab without tasks; `aoex actr show lab` | — |
| 2.2 | Its check is an `aoex` command that exists. A lab whose check cannot run is not a lab. | kept | `acds/lib/src/check.rs: fn check` → `acds/lib/src/fleet.rs: fn check_command` (against each family's CLI surface spec); tests `commands_are_checked_against_the_cli_surface_and_cards`, `a_lab_passes_on_its_exit_status_and_output` (`acds/lib/src/tests.rs`) | — |
| 3 | The levels build on each other: introduction, operator, administrator, advanced. | kept | `acds/specs/catalogs/curriculum/vocabulary.yaml: levels` (ordered, with code bands); `acds/specs/catalogs/curriculum/paths.yaml`; test `a_path_takes_its_courses_after_their_prerequisites` | — |
| 3.1 | A prerequisite is named, never assumed. | kept | `acds/lib/src/check.rs: fn check_catalogue` refuses an unknown prerequisite and a cycle (`find_cycle`); test `duplicates_unknown_prerequisites_and_cycles_are_refused` | — |
| 4 | A lesson is built from the documents of the families it covers. | kept | `acds/lib/src/check.rs: fn check_catalogue` refuses a lesson that names no documents or no families; sources resolved in the fleet by `fn check` | — |
| 4.1 | The lesson names its sources; the source stays where it is. | kept | lessons cite `ao-<family>/docs/md/<doc>.md#<anchor>` and the catalogue holds no copy; `acds/lib/src/fleet.rs: fn check_source`; test `anchors_are_slugs_section_numbers_or_row_ids` | — |
| 5 | A video lesson is planned as data and built from that plan. | partly kept | the plan format and build exist (`acds/lib/src/video.rs: fn parse`, `acds/scripts/video/build.py`, `aoex actr video plan\|build`); only 3 of the 30 video lessons have a script (`specs/video/*.md`), the check warns on the rest | a video script under `specs/video/` for every ready video lesson, then the warning raised to an error |
| 5.1 | What is shown on the screen is what the product shows. | kept | `term` scenes run their read-only `aoex` commands for real (`acds/scripts/video/build.py`), `gui` scenes are screenshots of the running family GUI (`acds/scripts/video/render.mjs: guiShots`); test `a_term_scene_runs_read_only_commands_only` | — |
| 6 | The courses are held to the same check as every other member's, in the suite's format and vocabulary. | kept | `lib/src/lib.rs: fn catalogue` reads the catalogue with the suite's `acds_lib::Catalogue`; `lib/src/tests.rs`: `the_embedded_catalogue_parses_and_checks_clean_alone`, `the_embedded_catalogue_checks_clean_against_the_fleet`; card `specs/run/wf/atomic/check.yaml` | — |
| 7 | The customer's own operators should be able to run the examples they learned on, on their own host, the day after. | kept | the labs' tasks and checks are real `aoex` commands checked against the CLI surface; `aoex actr setup lab` prepares a lab's directory on the operator's own host — the labs it builds on first — and `aoex actr check lab` grades it there; `aoex actr test lab --all true` proves every lab end to end (`acds/lib/src/labrun.rs`; tests `setup_prepares_an_earlier_lab_first_and_lists_the_preconditions`, `test_lab_proves_a_lab_end_to_end_and_skips_one_done_by_hand`) | — |
| M1 | *An operator who has only watched a restore has not seen one.* | kept | `specs/catalogs/curriculum/courses/AO124.yaml`: the restore lab, graded by `aoex pkmg verify --source ${LAB}/chain --target ${LAB}/restore --reference ${LAB}/src` | — |
| M2 | *The best lab is the one the learner later finds in production, unchanged.* | kept | lab commands are the product's own commands, refused when they leave the CLI surface (`acds/lib/src/fleet.rs: fn check_command`); no lab-only command exists | — |

kept 16 · partly kept 3 · not yet kept 0
