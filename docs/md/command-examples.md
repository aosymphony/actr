---
kind: reference
title: ACTR — examples of every command
---

# ACTR: examples of every command

13 commands, 28 examples. Find the task in the list, copy the call, change the names.

Names, paths and addresses are examples (`example.com`, `192.0.2.x`, `/srv/demo`). A secret is always a reference (`safe://…`, `file:…`, `env:…`), never a value.

What stands behind an example:

- **tested in** a scenario: the test suite runs a call with these parameters; names and paths are replaced here. *Needs the real system* means the scenario runs only where that system is present.
- **checked against the command's parameters**: every name and value is accepted, but nobody ran this call in a test.

Every parameter of a command: `aoex actr <command> --help`. The tests: [`tests.md`](tests.md).

## Find a task

**Look** (see, changing nothing)

| You want to | Command |
|---|---|
| List the courses by level, or their lessons | [`list curricula`](#actr-list-curricula) |
| One course (its outline), module or lesson in full: objectives, families, prerequisites, sources | [`show curriculum`](#actr-show-curriculum) |
| Write a course as a document | [`outline curriculum`](#actr-outline-curriculum) |
| A lab: its setup, tasks and the check that grades it | [`show lab`](#actr-show-lab) |
| Write a course's slide deck | [`outline slides`](#actr-outline-slides) |
| Write a course's trainer guide | [`outline trainer`](#actr-outline-trainer) |
| Show the scene plan of a video lesson's script | [`video plan`](#actr-video-plan) |

**Check** (judge whether it is right)

| You want to | Command |
|---|---|
| Grade a lab by running its check command | [`check lab`](#actr-check-lab) |
| Test a lab end to end | [`test lab`](#actr-test-lab) |
| Score a learner's answers to a quiz lesson | [`grade quiz`](#actr-grade-quiz) |
| Check the catalogue and every reference it makes into the fleet | [`check`](#actr-check) |

**Run** (start or steer work)

| You want to | Command |
|---|---|
| Prepare a lab | [`setup lab`](#actr-setup-lab) |

**Make & delete** (AO makes something new, or deletes it)

| You want to | Command |
|---|---|
| Build a video lesson | [`build video`](#actr-build-video) |

## Look

### actr list curricula

**List the courses by level, or their lessons**

```sh
aoex actr list curricula
```

Result: One line per course: code, track, lessons, minutes, title, audience. Checked against the command's parameters.

**List the lessons, not the courses; the answer as JSON, for a script**

```sh
aoex actr list curricula --lessons true --audience sales --output json
```

Shows: `--lessons true`, `--audience`, `--output json`. Tested in [`curriculum-and-videos`](../../specs/test/cli/wf/curriculum-and-videos.yaml).

### actr show curriculum

**One course (its outline), module or lesson in full: objectives, families, prerequisites, sources**

```sh
aoex actr show curriculum AO124
```

Result: The text `ao124-restore-verify`. Tested in [`curriculum-and-videos`](../../specs/test/cli/wf/curriculum-and-videos.yaml).

**The answer as JSON, for a script**

```sh
aoex actr show curriculum AO124 --output json
```

Shows: `--output json`. Checked against the command's parameters.

### actr outline curriculum

**Write a course as a document**

```sh
aoex actr outline curriculum AO124
```

Result: The course as Markdown: modules and lessons with their objectives, labs and quizzes. Tested in [`curriculum-and-videos`](../../specs/test/cli/wf/curriculum-and-videos.yaml).

**Write the result to a file or directory**

```sh
aoex actr outline curriculum AO124 --out /srv/demo/ao124.md
```

Shows: `--out`. Tested in [`curriculum-and-videos`](../../specs/test/cli/wf/curriculum-and-videos.yaml).

### actr show lab

**A lab: its setup, tasks and the check that grades it**

```sh
aoex actr show lab ao124-restore-verify
```

Result: The text `pkgm verify --source`. Tested in [`curriculum-and-videos`](../../specs/test/cli/wf/curriculum-and-videos.yaml).

**The answer as JSON, for a script**

```sh
aoex actr show lab ao124-restore-verify --output json
```

Shows: `--output json`. Checked against the command's parameters.

### actr outline slides

**Write a course's slide deck**

```sh
aoex actr outline slides AO124
```

Result: The slides as Markdown, separated by `---`; never an answer of the quiz. Checked against the command's parameters.

**Write the result to a file or directory**

```sh
aoex actr outline slides AO124 --out /srv/demo/slides.md
```

Shows: `--out`. Tested in [`quiz-and-trainer`](../../specs/test/cli/wf/quiz-and-trainer.yaml).

### actr outline trainer

**Write a course's trainer guide**

```sh
aoex actr outline trainer AO124
```

Result: The guide as Markdown: agenda, talking points, the solution of every lab, the key of the quiz. Checked against the command's parameters.

**Write the result to a file or directory**

```sh
aoex actr outline trainer AO124 --out /srv/demo/trainer.md
```

Shows: `--out`. Tested in [`quiz-and-trainer`](../../specs/test/cli/wf/quiz-and-trainer.yaml).

### actr video plan

**Show the scene plan of a video lesson's script**

```sh
aoex actr video plan ao102-prot-intro --output json
```

Shows: `--output json`. Result: One entry per scene: its kind, what it shows and what is said. Tested in [`curriculum-and-videos`](../../specs/test/cli/wf/curriculum-and-videos.yaml).

## Check

### actr check lab

**Grade a lab by running its check command**

```sh
aoex actr check lab ao124-restore-verify
```

Result: `--dry-run` prints the command and runs nothing. Checked against the command's parameters.

**The answer as JSON, for a script; run another build of aoex**

```sh
aoex actr check lab ao124-backup-full --aoex /srv/demo/aoex --lab-dir /srv/demo/lab --output json
```

Shows: `--aoex`, `--lab-dir`, `--output json`. Tested in [`lab-grading`](../../specs/test/cli/wf/lab-grading.yaml).

**A call that ends with an error**

```sh
aoex actr check lab ao102-prot-intro
```

Shows: a call that fails. Result: The text `not a lab`. Tested in [`lab-grading`](../../specs/test/cli/wf/lab-grading.yaml).

### actr test lab

**Test a lab end to end**

```sh
aoex actr test lab ao121-run-a-demo --aoex /srv/demo/aoex --lab-root /srv/demo/test
```

Shows: `--aoex`, `--lab-root`. Result: Exit 1 when a lab fails. Tested in [`lab-setup-and-test`](../../specs/test/cli/wf/lab-setup-and-test.yaml).

**The answer as JSON, for a script**

```sh
aoex actr test lab ao124-backup-full --aoex /srv/demo/aoex --lab-root /srv/demo/test --output json
```

Shows: `--output json`. Tested in [`lab-setup-and-test`](../../specs/test/cli/wf/lab-setup-and-test.yaml).

**See what would happen, and change nothing**

```sh
aoex actr test lab --dry-run true
```

Shows: `--dry-run true`. Result: What it would do; nothing is changed. Checked against the command's parameters.

### actr grade quiz

**Score a learner's answers to a quiz lesson**

```sh
aoex actr grade quiz ao124-quiz
```

Result: Passes at the quiz's pass mark (default 70 %): exit 0, else 1. Checked against the command's parameters.

**The answer as JSON, for a script**

```sh
aoex actr grade quiz ao124-quiz --output json
```

Shows: `--output json`. Checked against the command's parameters.

### actr check

**Check the catalogue and every reference it makes into the fleet**

```sh
aoex actr --catalogue /srv/demo/cat check
```

Shows: `--catalogue`. Result: Errors exit 1; warnings are listed. Tested in [`catalogue-check`](../../specs/test/cli/wf/catalogue-check.yaml).

**With a directory of fleet checkouts**

```sh
aoex actr --catalogue /srv/demo/cat check --fleet-root /srv/demo/fleet
```

Shows: `--fleet-root`. Result: The text `checked 2 source(s), 2 command(s)`. Tested in [`catalogue-check`](../../specs/test/cli/wf/catalogue-check.yaml).

**The answer as JSON, for a script**

```sh
aoex actr --catalogue /srv/demo/cat check --fleet-root /srv/demo/fleet --output json
```

Shows: `--output json`. Tested in [`catalogue-check`](../../specs/test/cli/wf/catalogue-check.yaml).

## Run

### actr setup lab

**Prepare a lab**

```sh
aoex actr setup lab ao124-backup-delta --lab-dir /srv/demo/dry --dry-run true
```

Shows: `--lab-dir`, `--dry-run true`. Result: Stops at the first command that fails (exit 1). Tested in [`lab-setup-and-test`](../../specs/test/cli/wf/lab-setup-and-test.yaml).

**The answer as JSON, for a script; run another build of aoex**

```sh
aoex actr setup lab ao124-backup-delta --aoex /srv/demo/aoex --lab-dir /srv/demo/delta --output json
```

Shows: `--aoex`, `--output json`. Tested in [`lab-setup-and-test`](../../specs/test/cli/wf/lab-setup-and-test.yaml).

## Make & delete

### actr build video

**Build a video lesson**

```sh
aoex actr build video
```

Result: The files `<lesson>.mp4`, its subtitles and its poster under `$AO_DATA/actr/video/<lesson>/`. Checked against the command's parameters.

**The answer as JSON, for a script**

```sh
aoex actr build video --output json
```

Shows: `--output json`. Checked against the command's parameters.

## Without an example

- `delete policy`, `get policy`, `set policy`: the same in every family
