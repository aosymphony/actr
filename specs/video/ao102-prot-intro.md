---
lesson: ao102-prot-intro
title: Protect in one picture — backup, restore, archive, recover
---

# Protect in one picture — backup, restore, archive, recover

The video script of lesson ao102-prot-intro (course AO102). One `##`
heading per scene: `slide` (a slide built from the scene), `gui` (a
recording of the prot family GUI), `term` (a recording of a terminal).
The narration is what the voice says, word for word; the facts are those
of ao-prot/README.md, ao-prot/docs/md/commands.md and
ao-prot/docs/md/demo-prot-ba-re-vf.md.

## 1. slide: What Protect does

**Shows:** The title "AO Protect" and four verbs in a row — backup, restore, archive, recover — under the line "protects assets and brings them back".

**Narration:** AO Protect protects your assets and brings them back. Filesystems, databases, virtual machines, Kubernetes and storage. Everything it does comes down to four verbs: backup, restore, archive and recover. In the next minutes you will see what each one means, and what sits underneath.

```visual
layout: title
title: AO Protect
blocks:
- {type: lead, text: "protects assets and brings them back", at: 1}
- {type: note, text: "filesystems · databases · virtual machines · Kubernetes · storage", at: 2}
- {type: pills, items: [backup, restore, archive, recover], at: 3}
```

## 2. slide: Four verbs on one substrate

**Shows:** Two layers. On top prot with backup, restore, archive, recover; below pkmg with pack and unpack. Arrows: backup → pack, archive → pack with retention, restore → unpack, recover → unpack plus verify.

**Narration:** Protect does not pack data itself. Underneath is the pack and unpack substrate, the pkmg family. A backup is a pack. A restore is an unpack. An archive is a pack with a retention policy: retention is what makes it an archive rather than a backup. And recover is a restore with a verification drill. Protect adds the policy and the meaning of the assets; the packing is the substrate's.

```visual
blocks:
- type: layers
  rows:
  - {label: "prot", items: [backup, restore, archive, recover], at: 1}
  - {label: "pkmg", items: [pack, unpack], at: 2}
- type: table
  head: [verb, is]
  rows:
  - {cells: [backup, "pack"], at: 3}
  - {cells: [restore, "unpack"], at: 4}
  - {cells: [archive, "pack + a retention policy"], at: 5}
  - {cells: [recover, "restore + a verification drill"], at: 6}
- {type: note, text: "prot adds the policy and the meaning of the assets — the packing is the substrate's", at: 7}
```

## 3. slide: Two independent policies

**Shows:** Two axes. Horizontal: retention, from short-term to long-term. Vertical: redundancy, the 3-2-1-1-0 rule — copies, media, offsite, offline, zero errors.

**Narration:** Two policies apply on top, and they are independent of each other. Retention says how long a backup is kept. Redundancy follows the three-two-one-one-zero rule: three copies, on two media, one offsite, one offline, and zero errors on verification. You choose them separately, per protected asset.

```visual
blocks:
- type: columns
  columns:
  - {head: "retention", lines: ["how long a backup is kept", "short-term … long-term"], at: 2}
  - {head: "redundancy: 3-2-1-1-0", lines: ["3 copies", "2 media", "1 offsite", "1 offline", "0 errors on verification"], at: 3}
- {type: note, text: "independent of each other — chosen separately, per protected asset", at: 4}
```

## 4. slide: Files and logical assets

**Shows:** Left, a filesystem walked and packed directly. Right, a database, a VM and a cluster, each with its own tool (RMAN, pg_dump, the VM API) producing a consistent stream that pkmg packs.

**Narration:** A filesystem or a storage volume is walked and packed directly. A database, a virtual machine or a Kubernetes cluster is different: Protect drives the asset's own tool, for example RMAN or pg dump, to produce a consistent stream, and the substrate packs that stream. Either way the result is the same kind of chain.

```visual
blocks:
- type: columns
  columns:
  - {head: "a filesystem · a storage volume", lines: ["walked", "packed directly"], at: 1}
  - {head: "a database · a VM · a Kubernetes cluster", lines: ["the asset's own tool: RMAN, pg_dump, the VM API", "a consistent stream", "the substrate packs the stream"], at: 2}
- {type: statement, text: "Either way: the same kind of chain.", at: 3}
```

## 5. gui: A backup is a run of the workflow engine

**Shows:** The prot GUI. The command window of `backup` with its source and target; the runs table of the workflow engine.

**Narration:** In the GUI, a backup is a command with a form: the source, the target chain, and the parameters of pack. When you submit it, the GUI does not run it. It queues it for the workflow engine, which runs it like any other workflow. That is why a backup can follow the production day, wait for a calendar, and resume at the step that failed.

```visual
family: prot
shots:
- at: 1
  steps: [{click: 'text="Commands"'}, {click-row: "Back Up a Source into a Chain", cell: 2}]
  highlight: "text=aoex prot backup"
  caption: "backup — a command with a form: source, target, the parameters of pack"
- at: 3
  steps: [{click: 'text="Runs"'}]
  highlight: "text=engine: workflow daemon"
  caption: "the runs of the workflow engine"
```

## 6. term: The same on the command line

**Shows:** A terminal: `aoex prot backup --help` narrowed to `--source`, `--target` and `--mode`, then `aoex pkmg chain verify` on the demo's chain, printing the chain's state.

**Narration:** On the command line it is the same command. aoex prot backup, with a source, a target and a mode, full or delta. And to check what was written, aoex pkmg chain verify: it reads the chain without changing anything, and tells you its state.

```visual
commands:
- run: aoex prot backup --help
  keep: '^\s+--(source|target|mode) '
  at: 2
- run: aoex pkmg chain verify --source $AO_DATA/prot/example/chains/demo-prot-ba-re-vf-1/chain
  at: 3
note: "--help narrowed to --source, --target and --mode; verify on the demo's chain"
```

## 7. gui: Proof, not trust

**Shows:** The demo demo-prot-ba-re-vf-1 in the runs table: its child runs — backup-full, the five changes, backup-delta, the-delta-matches, restore, verify-restore — each ok.

**Narration:** Protect is built to be proven. The volume demo backs up a test tree, applies five recorded changes, backs up the delta, and proves the delta found exactly those changes. Then it restores and verifies the result twice: against the chain, entry for entry, and against the source tree, byte for byte. Each step is a child run you can open.

```visual
family: prot
shots:
- at: 1
  steps: [{click: 'text="Commands"'}, {click: 'text="Runs"'}, {click: 'tr:has-text("demo-prot-ba-re-vf-1") >> text=▸'}]
  caption: "demo-prot-ba-re-vf-1 — every step a child run"
- at: 3
  steps: [{scroll: 'tr:has-text("the-report")'}]
  highlight: 'tr:has-text("the-delta-matches")'
  caption: "the-delta-matches · restore · verify-restore — each ok"
```

## 8. slide: What to remember

**Shows:** Three lines: "backup = pack, restore = unpack, archive = pack + retention"; "retention and 3-2-1-1-0 are independent"; "every backup is a workflow run you can prove".

**Narration:** Three things to remember. Backup is pack, restore is unpack, and archive is pack with retention. Retention and redundancy are separate choices. And every backup is a workflow run you can follow, resume and prove. Next: chains and packages, the record a backup writes.

```visual
blocks:
- type: bullets
  items:
  - {text: "backup = pack, restore = unpack, archive = pack + retention", at: 2}
  - {text: "retention and 3-2-1-1-0 are independent", at: 3}
  - {text: "every backup is a workflow run you can prove", at: 4}
```
