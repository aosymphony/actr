---
kind: reference
topic: results
---

# ACTR results

*What a run of AO Academy customer training leaves behind for a person, in the three classes of results: outputs, statuses and events. The GUI shows them in Results; `aoex actr results list | show | open` reads them.*

## Outputs

| Command | Result | Where |
|---|---|---|
| `video build <lesson>` | **the video lesson** (MP4), **its narration** (SRT) and **its poster** (PNG) | `$AO_DATA/actr/video/<lesson>/` |
| `curriculum outline <course> --out FILE` | **the course outline** (Markdown) | `--out` |

- They are declared in `specs/run/results.yaml` and folded into the cards' `results:`.
- A document command given no `--out` prints it: no result is recorded.
- The example workflow `actr-customer-training` writes its documents under `$AO_DATA/actr/example/` and declares them as its results.

## Statuses

- **check** — the gate: errors exit 1, warnings are listed.
- **lab check** — a lab graded: pass exits 0, fail 1.

## Events

- Every run's messages (Results → Messages), each with its message id `ACTR<NNNN><I|W|E>`.
- The family's catalogue `specs/msgs/messages.yaml` holds the shared blocks only: the policy command (8001–8004) and the dry run (8120–8122).
