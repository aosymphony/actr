---
kind: reference
topic: providers
---

# ACTR providers

*The outside systems AO Academy customer training works with. ACTR keeps no provider catalogue of its own (no `specs/provision/providers.yaml`) and provisions nothing: its catalogue is data compiled into the binary, and it reads the fleet.*

## What it reads

| What | For |
|---|---|
| the fleet's documents and commands | `check` proves every source and command the catalogue names — the checkouts under `--fleet-root`, else the installation under `$AO_HOME` |
| `aoex` | `lab check` runs a lab's check command with it (`--aoex`, `AO_ACTR_AOEX`) |

## The video toolchain

`video build` uses the suite's tools, named in `$AO_HOME/config/acds/video.toml` ([`../../../ao-acds/docs/md/configs.md`](../../../ao-acds/docs/md/configs.md)); `aoex acds video tools` shows where each one is and what is missing:

| Tool | For |
|---|---|
| piper (piper-tts) and its voice | the narration |
| ffmpeg, ffprobe | the encoding and the assembly |
| bun or node | runs the scene renderer |
| Playwright and its chromium | draws the scenes |
| python3 with PyYAML | the build's driver |

- A missing tool refuses the build by name; nothing is downloaded.
- A `gui` scene reads the family GUI of the estate on this host (`gui-host`).
