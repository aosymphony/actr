---
kind: reference
title: ACTR — examples of every command
---

# ACTR: examples of every command

13 commands, 30 examples. Find the task in the list, copy the call, change the names.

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

Checked against the command's parameters.

**List the lessons, not the courses; the answer as JSON, for a script**

```sh
aoex actr list curricula --lessons true --audience sales --output json
```

Shows: `--lessons true`, `--audience`, `--output json`. Tested in [`curriculum-and-videos`](../../specs/test/cli/wf/curriculum-and-videos.yaml).

### actr show curriculum

**One course (its outline), module or lesson in full: objectives, families, prerequisites, sources**

```sh
aoex actr show curriculum '<id>'
```

Checked against the command's parameters.

**The answer as JSON, for a script**

```sh
aoex actr show curriculum '<id>' --output json
```

Shows: `--output json`. Checked against the command's parameters.

### actr outline curriculum

**Write a course as a document**

```sh
aoex actr outline curriculum AO124
```

Tested in [`curriculum-and-videos`](../../specs/test/cli/wf/curriculum-and-videos.yaml).

**Write the result to a file or directory**

```sh
aoex actr outline curriculum AO124 --out /srv/demo/ao124.md
```

Shows: `--out`. Tested in [`curriculum-and-videos`](../../specs/test/cli/wf/curriculum-and-videos.yaml).

### actr show lab

**A lab: its setup, tasks and the check that grades it**

```sh
aoex actr show lab '<id>'
```

Checked against the command's parameters.

**The answer as JSON, for a script**

```sh
aoex actr show lab '<id>' --output json
```

Shows: `--output json`. Checked against the command's parameters.

### actr outline slides

**Write a course's slide deck**

```sh
aoex actr outline slides AO101
```

Checked against the command's parameters.

**Write the result to a file or directory**

```sh
aoex actr outline slides AO124 --out /srv/demo/slides.md
```

Shows: `--out`. Tested in [`quiz-and-trainer`](../../specs/test/cli/wf/quiz-and-trainer.yaml).

### actr outline trainer

**Write a course's trainer guide**

```sh
aoex actr outline trainer AO101
```

Checked against the command's parameters.

**Write the result to a file or directory**

```sh
aoex actr outline trainer AO124 --out /srv/demo/trainer.md
```

Shows: `--out`. Tested in [`quiz-and-trainer`](../../specs/test/cli/wf/quiz-and-trainer.yaml).

### actr video plan

**Show the scene plan of a video lesson's script**

```sh
aoex actr video plan '<lesson>'
```

Checked against the command's parameters.

**The answer as JSON, for a script**

```sh
aoex actr video plan ao102-prot-intro --output json
```

Shows: `--output json`. Tested in [`curriculum-and-videos`](../../specs/test/cli/wf/curriculum-and-videos.yaml).

## Check

### actr check lab

**Grade a lab by running its check command**

```sh
aoex actr check lab '<id>'
```

Result: `--dry-run` prints the command and runs nothing. Checked against the command's parameters.

**The answer as JSON, for a script; The aoex to grade with**

```sh
aoex actr check lab ao124-backup-full --aoex /srv/demo/aoex --lab-dir /srv/demo/lab --output json
```

Shows: `--aoex`, `--lab-dir`, `--output json`. Tested in [`lab-grading`](../../specs/test/cli/wf/lab-grading.yaml).

**A call that is refused**

```sh
aoex actr check lab ao102-prot-intro
```

Shows: a call the command does not accept. Result: The text `not a lab`. Tested in [`lab-grading`](../../specs/test/cli/wf/lab-grading.yaml).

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
aoex actr grade quiz '<id>'
```

Result: GRADE a quiz: the answers (`--answers a,c,b`, a letter per question in order; absent = one answer per line on standard input, the questions asked when it is a terminal) against the quiz's answers. Checked against the command's parameters.

**The answer as JSON, for a script**

```sh
aoex actr grade quiz '<id>' --output json
```

Shows: `--output json`. Checked against the command's parameters.

### actr check

**Check the catalogue and every reference it makes into the fleet**

```sh
aoex actr --catalogue /srv/demo/cat check
```

Shows: `--catalogue`. Result: Errors exit 1; warnings are listed. Tested in [`catalogue-check`](../../specs/test/cli/wf/catalogue-check.yaml).

**A directory of fleet checkouts**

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
aoex actr setup lab '<id>'
```

Result: Stops at the first command that fails (exit 1). Checked against the command's parameters.

**The answer as JSON, for a script; The aoex to run with**

```sh
aoex actr setup lab ao124-backup-delta --aoex /srv/demo/aoex --lab-dir /srv/demo/delta --output json
```

Shows: `--aoex`, `--lab-dir`, `--output json`. Tested in [`lab-setup-and-test`](../../specs/test/cli/wf/lab-setup-and-test.yaml).

**See what would happen, and change nothing**

```sh
aoex actr setup lab ao124-backup-delta --lab-dir /srv/demo/dry --dry-run true
```

Shows: `--dry-run true`. Result: What it would do; nothing is changed. Tested in [`lab-setup-and-test`](../../specs/test/cli/wf/lab-setup-and-test.yaml).

## Make & delete

### actr build video

**Build a video lesson**

```sh
aoex actr build video
```

Checked against the command's parameters.

**The answer as JSON, for a script**

```sh
aoex actr build video --output json
```

Shows: `--output json`. Checked against the command's parameters.

## Without an example

- `delete policy`, `get policy`, `set policy`: the same in every family
