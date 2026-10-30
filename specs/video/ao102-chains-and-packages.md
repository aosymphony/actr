---
lesson: ao102-chains-and-packages
title: Chains and packages
---

# Chains and packages

The video script of lesson ao102-chains-and-packages (course AO102). The
facts are those of ao-pkmg/README.md, ao-pkmg/docs/md/data-model.md,
ao-pkmg/docs/md/commands.md, ao-pkcm/README.md and ao-ctnr/README.md.

## 1. slide: The record a backup writes

**Shows:** The title "Chains and packages", the line "the record a backup writes" and a row of boxes labelled 1, 2, 3, 4 joined by arrows.

**Narration:** Every backup, archive and migration in AO writes the same kind of record: a chain of packages. In this lesson you will see what a chain is, what a package holds, and why you can check a chain without the software that wrote it.

```visual
layout: title
title: Chains and packages
blocks:
- {type: lead, text: "the record a backup writes", at: 1}
- type: chain
  packages:
  - {n: 1, at: 1}
  - {n: 2, at: 1}
  - {n: 3, at: 1}
  - {n: 4, at: 1}
```

## 2. slide: A chain is a directory that contains a chain

**Shows:** A directory tree: `chain/` with `chain.meta` and `packages/1`, `packages/2`, `packages/3`. A note: "any name — chain preferred".

**Narration:** A chain is a directory that contains a chain. It is recognised by its content, its chain meta file and its packages, not by its name. Any name works; the name chain is preferred. Inside, the packages are numbered one, two, three, in the order they were written.

```visual
blocks:
- type: tree
  lines:
  - {text: "chain/  # any name — chain preferred", at: 1}
  - {text: "├── chain.meta", at: 2}
  - {text: "└── packages/", at: 2}
  - {text: "    ├── 1/  # in the order they were written", at: 4}
  - {text: "    ├── 2/", at: 4}
  - {text: "    └── 3/", at: 4}
- {type: note, text: "recognised by its content, not by its name", at: 2}
```

## 3. slide: Full, delta, synthetic

**Shows:** Package 1 labelled "full", packages 2 and 3 labelled "delta", package 4 labelled "synthetic full — made from the chain, the source not read".

**Narration:** The first package is a full: everything the source held. The next ones are deltas: only what changed since the package before, found by comparing two complete crawls. After many deltas, a synthetic full can be made from the chain itself, without reading the source again. A restore then reads fewer packages.

```visual
blocks:
- type: chain
  packages:
  - {n: 1, label: "full — everything the source held", at: 1}
  - {n: 2, label: "delta — what changed", at: 2}
  - {n: 3, label: "delta", at: 2}
  - {n: 4, alt: true, label: "synthetic full — made from the chain, the source not read", at: 3}
- {type: note, text: "a restore then reads fewer packages", at: 4}
```

## 4. slide: Inside a package

**Shows:** One package opened: containers holding the content, the containers' metadata, the crawl (every file the pack saw), the location of every file of its view, and the package-meta file, marked "written last".

**Narration:** A package keeps its content in containers. Beside them it keeps the crawl, every file it saw, and where every file of its view lives, in this package or in an earlier one. The package meta file is written last. A package without it is not finished, so a crash can never leave a package that looks complete.

```visual
blocks:
- type: tree
  lines:
  - {text: "packages/2/", at: 1}
  - {text: "├── containers/  # the content", at: 1}
  - {text: "├── containers-meta.msgpack  # the containers' metadata", at: 1}
  - {text: "├── files-meta.parquet  # the crawl: every file it saw", at: 2}
  - {text: "├── files-location.parquet  # where every file of its view lives", at: 2}
  - {text: "└── package-meta.msgpack  # written last", at: 3}
- {type: note, text: "no package-meta, no finished package — a crash never leaves one that looks complete", at: 4}
```

## 5. term: Look at a chain

**Shows:** A terminal: `aoex pkmg chain verify --source $AO_DATA/prot/example/chains/demo-prot-ba-re-vf-1/chain`, printing the chain's root, its source, its package count and the state `chain`.

**Narration:** To look at a chain, ask aoex pkmg chain verify. It is read only. It tells you where the chain is, which source it protects, how many packages it holds, and its state. Exit zero means it is a chain.

```visual
commands:
- run: aoex pkmg chain verify --source $AO_DATA/prot/example/chains/demo-prot-ba-re-vf-1/chain
  at: 1
note: "read-only: writes nothing"
```

## 6. slide: Check and verify

**Shows:** Two columns. "check" (pkcm check): before a run — is the target a chain of this source, is the mode possible, are the needed packages there. "verify" (pkcm verify): after — integrity, signatures, restorability.

**Narration:** Two words you will meet often. Check asks before a run whether the run is possible: is the target a chain of this source, is a delta allowed, are the packages it needs there. Check writes nothing. Verify asks after the fact whether what was written is sound: its integrity, its signatures, and whether everything a restore would need is present.

```visual
blocks:
- type: columns
  columns:
  - {head: "check — before a run (pkcm check)", lines: ["is the target a chain of this source?", "is the mode possible — a delta allowed?", "are the packages it needs there?", "writes nothing"], at: 2}
  - {head: "verify — after (pkcm verify)", lines: ["integrity", "signatures", "everything a restore needs is present"], at: 4}
```

## 7. slide: Verifiable without a network

**Shows:** A Merkle tree over the package's content, a signature binding it to a certificate chain, and a seal with stapled revocation lists and a trusted timestamp.

**Narration:** Content in a package is addressed by its hash, and a Merkle tree over it lets you verify a package, or audit a whole chain, offline. A package can be signed, and sealed with its revocation lists and a trusted timestamp stapled to it. Years later it can still be validated, with no network and no external service.

```visual
blocks:
- type: row
  align: center
  blocks:
  - type: svg
    at: 1
    flex: 1
    svg: |
        <svg viewBox="0 0 680 560" xmlns="http://www.w3.org/2000/svg">
          <g stroke="#2f4a63" stroke-width="3" fill="none">
            <line x1="330" y1="110" x2="190" y2="250"/><line x1="330" y1="110" x2="470" y2="250"/>
            <line x1="190" y1="300" x2="90" y2="420"/><line x1="190" y1="300" x2="250" y2="420"/>
            <line x1="470" y1="300" x2="410" y2="420"/><line x1="470" y1="300" x2="570" y2="420"/>
          </g>
          <g font-size="30" text-anchor="middle">
            <rect x="230" y="60" width="200" height="60" rx="12" fill="#2f4a63"/><text x="330" y="101" fill="#fff" font-weight="700">root</text>
            <rect x="120" y="250" width="140" height="56" rx="12" fill="#dfe5ea"/><text x="190" y="288" fill="#2f4a63">hash</text>
            <rect x="400" y="250" width="140" height="56" rx="12" fill="#dfe5ea"/><text x="470" y="288" fill="#2f4a63">hash</text>
            <rect x="30" y="420" width="120" height="56" rx="10" fill="#fff" stroke="#d3d0c8" stroke-width="2"/><text x="90" y="457" fill="#5d6570" font-size="24">content</text>
            <rect x="190" y="420" width="120" height="56" rx="10" fill="#fff" stroke="#d3d0c8" stroke-width="2"/><text x="250" y="457" fill="#5d6570" font-size="24">content</text>
            <rect x="350" y="420" width="120" height="56" rx="10" fill="#fff" stroke="#d3d0c8" stroke-width="2"/><text x="410" y="457" fill="#5d6570" font-size="24">content</text>
            <rect x="510" y="420" width="120" height="56" rx="10" fill="#fff" stroke="#d3d0c8" stroke-width="2"/><text x="570" y="457" fill="#5d6570" font-size="24">content</text>
            <text x="330" y="535" fill="#1d2733" font-size="32" font-weight="700">addressed by hash · a Merkle tree</text>
          </g>
        </svg>
  - type: cards
    columns: 1
    flex: 1.3
    cards:
    - {head: "signed", body: "a signature binds the package to a certificate chain", at: 2}
    - {head: "sealed", body: "revocation lists and a trusted timestamp stapled to it", at: 2}
- {type: note, text: "verified offline — no network, no external service", at: 3}
```

## 8. gui: Chains in the GUI

**Shows:** The prot GUI's chains view: the demo's chain, its packages 1 and 2 with their kind and size, one package opened.

**Narration:** In the GUI, chains are discovered, not declared: the daemon scans its chain roots and lists what it finds. Open a chain to see its packages, and a package to see what it holds.

```visual
family: prot
shots:
- at: 1
  steps: [{click: "text=STORE"}, {click: "text=EXAMPLE"}, {click: 'text="Commands"', nth: 1}, {click: 'text="Chains"'}]
  caption: "chains found in the chain roots, not declared"
- at: 2
  steps: [{click: 'td:has-text("demo-prot-ba-re-vf-1/chain")'}]
  caption: "a chain: its packages 1 and 2 — package 2 opened"
```

## 9. slide: What to remember

**Shows:** Three lines: "a chain = a directory that contains packages 1, 2, 3 …"; "full, delta, synthetic"; "check before, verify after — offline".

**Narration:** A chain is a directory of numbered packages. Packages are full, delta or synthetic. Check before a run, verify after, and a chain can be verified without the software that wrote it.

```visual
blocks:
- type: bullets
  items:
  - {text: "a chain = a directory that contains packages 1, 2, 3 …", at: 1}
  - {text: "full, delta, synthetic", at: 2}
  - {text: "check before, verify after — offline", at: 3}
```
