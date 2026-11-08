---
kind: reference
topic: configs
---

# AO Academy, customer training — configuration

*What `aoex actr` reads besides its arguments.*

| setting | where | what |
|---|---|---|
| `AO_ACTR_CATALOGUE` | environment (or `--catalogue`) | a catalogue directory read instead of the compiled-in copy |
| `AO_ACTR_AOEX` | environment (or `--aoex`) | the aoex a lab is graded with |
| `AO_HOME` | environment | the installation `check` reads without `--fleet-root` (default `/appl/ao`); the home of the suite's video configuration, `$AO_HOME/config/acds/video.toml` (ao-acds docs/md/configs.md) |
| `AO_DATA` | environment | the root of its working directories, `$AO_DATA/actr/` — labs (default lab directories) and video (default `/dat/ao`) |

`aoex actr` keeps no state. It writes files only in `video build`: the video under `$AO_DATA/actr/video/<lesson>/`, its working files under `$AO_DATA/scratch/actr/video/`. The parameter policies of
`policy set | get` are the fleet's (ao-clap).
