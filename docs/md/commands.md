---
kind: reference
topic: commands
---

# AO Academy, customer training — commands

*Every `aoex actr` command.*

Every command takes `--output text|json`; `--catalogue DIR`
(`AO_ACTR_CATALOGUE`) reads another copy of the catalogue. Every
command reads only, except the graders, which run one read-only aoex
command, `build video`, which writes the video, and the documents, which
write the file their `--out` names.

| command | what it does |
|---|---|
| `aoex actr list curriculums [--level L] [--track T] [--audience A] [--lessons]` | the courses by level — code, track, lessons, time, title, audience; `--lessons` lists the lessons |
| `aoex actr show curriculum <id>` | a course (its outline), a module or a lesson in full: objectives, families, prerequisites, sources, the lab or the quiz |
| `aoex actr outline curriculum <course> [--out FILE]` | a course as a document (Markdown): its modules and lessons with objectives, families and sources, every lab's setup, tasks and check, every quiz's questions — never an answer; written to `--out`, else printed |
| `aoex actr show lab <lab>` | a lab: its setup, its tasks and the check that grades it |
| `aoex actr check lab <lab> [--lab-dir DIR] [--aoex PATH] [--dry-run]` | GRADE a lab: its check command runs with `LAB` set to the lab directory (default `$AO_DATA/actr/labs/<lab>`), the given aoex first on PATH; pass exits 0, fail 1 |
| `aoex actr video plan <lesson>` | the scene plan of a video lesson's script (`specs/video/<lesson>.md`): each scene's kind, what it shows, its narration, its length |
| `aoex actr build video <lesson> \| --all-pilot [--scenes N,…]` | the video: MP4 (a chapter per scene), SRT and poster into `$AO_DATA/actr/video/<lesson>/`, by the suite's pipeline (tools: `$AO_HOME/config/acds/video.toml`) |
| `aoex actr check [--fleet-root DIR]` | THE GATE: the catalogue against itself and against the fleet (the checkouts with `--fleet-root`, else `$AO_HOME`); errors exit 1 |
| `aoex actr set \| get policy` | the fleet's parameter policies (ao-clap) |
