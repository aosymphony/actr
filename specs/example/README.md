# ACTR examples

What ships under `specs/example`: one runnable workflow per example (`wf/`). This page is what the GUI's examples documents window shows for the actr family.

- Every example runs in its own sandbox: `AO_HOME`, `AO_DATA` and `HOME` are directories of the run.

## Run them

```sh
aoex sdlc run example --family actr --list-only true          # the examples by name
aoex sdlc run example --family actr             # every example, as a smoke test
aoex sdlc run example --family actr --name set-policy-get-policy
```

## The examples

| Example | Command | What it shows |
|---|---|---|
| `actr-customer-training` | — | ACTR — the customer training material as documents: the course DEMO_INTRO_COURSE and the course COURSE as course outlines (modules, lessons, objectives, labs with their checks, quizzes without answers), the lab sheet of LAB, and the scene plan of the video lesson LESSON. PARAMETERS the two courses whose outlines are written, the lab whose sheet is written, the video lesson whose scene plan is written, the output format of what each step prints, and where the documents land (DEMO_DOCS). STEPS 1 the-introduction 2 the-operator-course 3 a-lab-sheet 4 a-video-plan EXPECTED every run ok; four documents in DEMO_DOCS, written by this run: <intro course>-outline.md, <course>-outline.md, lab-<lab>.txt, video-plan-<lesson>.txt. NEEDS actr; a few kilobytes under $AO_DATA. Nothing is graded and no video is built (`aoex actr check lab`, `aoex actr build video` do that). |

## Policies — group `govern`

| Example | Command | What it shows |
|---|---|---|
| `set-policy-get-policy` | `set policy`, `get policy` | the parameters of `list curricula` (--lessons true) stored as policy `with-lessons`: a dry run, version 1, version 2, shown by `get policy` (all, by name, by name@version, JSON); a foreign flag and an unknown name refused |
