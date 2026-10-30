---
lesson: ao102-chains-and-packages
title: Chains and packages
---

# Chains and packages

The video script of lesson ao102-chains-and-packages (course AO102). The
facts are those of ao-pkmg/README.md, ao-pkmg/docs/md/data-model.md,
ao-pkmg/docs/md/commands.md, ao-pkcm/README.md and ao-ctnr/README.md.

## 1. slide: The record a backup writes

**Shows:** The title "Chains and packages" and a row of boxes labelled 1, 2, 3, 4 joined by arrows, under the word "chain".

**Narration:** Every backup, archive and migration in AO writes the same kind of record: a chain of packages. In this lesson you will see what a chain is, what a package holds, and why you can check a chain without the software that wrote it.

## 2. slide: A chain is a directory that contains a chain

**Shows:** A directory tree: `chain/` with `chain.meta` and `packages/1`, `packages/2`, `packages/3`. A note: "any name — chain preferred".

**Narration:** A chain is a directory that contains a chain. It is recognised by its content, its chain meta file and its packages, not by its name. Any name works; the name chain is preferred. Inside, the packages are numbered one, two, three, in the order they were written.

## 3. slide: Full, delta, synthetic

**Shows:** Package 1 labelled "full", packages 2 and 3 labelled "delta", package 4 labelled "synthetic full — made from the chain, the source not read".

**Narration:** The first package is a full: everything the source held. The next ones are deltas: only what changed since the package before, found by comparing two complete crawls. After many deltas, a synthetic full can be made from the chain itself, without reading the source again. A restore then reads fewer packages.

## 4. slide: Inside a package

**Shows:** One package opened: containers holding the content, the containers' metadata, the record of what this package changed, the location of every file of its view, and the package-meta file, marked "written last".

**Narration:** A package keeps its content in containers. Beside them it records which files it changed, and where every file of its view lives, in this package or in an earlier one. The package meta file is written last. A package without it is not finished, so a crash can never leave a package that looks complete.

## 5. term: Look at a chain

**Shows:** A terminal: `aoex pkmg chain verify --source $AO_DATA/prot/example/chains/demo-prot-ba-re-vf-1/chain`, printing the chain's root, its source, its package count and the state `chain`.

**Narration:** To look at a chain, ask aoex pkmg chain verify. It is read only. It tells you where the chain is, which source it protects, how many packages it holds, and its state. Exit zero means it is a chain.

## 6. slide: Check and verify

**Shows:** Two columns. "check" (pkcm check): before a run — is the target a chain of this source, is the mode possible, are the needed packages there. "verify" (pkcm verify): after — integrity, signatures, restorability.

**Narration:** Two words you will meet often. Check asks before a run whether the run is possible: is the target a chain of this source, is a delta allowed, are the packages it needs there. Check writes nothing. Verify asks after the fact whether what was written is sound: its integrity, its signatures, and whether everything a restore would need is present.

## 7. slide: Verifiable without a network

**Shows:** A Merkle tree over the package's content, a signature binding it to a certificate chain, and a seal with stapled revocation lists and a trusted timestamp.

**Narration:** Content in a package is addressed by its hash, and a Merkle tree over it lets you verify a package, or audit a whole chain, offline. A package can be signed, and sealed with its revocation lists and a trusted timestamp stapled to it. Years later it can still be validated, with no network and no external service.

## 8. gui: Chains in the GUI

**Shows:** The prot GUI's chains view: the demo's chain, its packages 1 and 2 with their kind and size, one package opened.

**Narration:** In the GUI, chains are discovered, not declared: the daemon scans its chain roots and lists what it finds. Open a chain to see its packages, and a package to see what it holds.

## 9. slide: What to remember

**Shows:** Three lines: "a chain = a directory that contains packages 1, 2, 3 …"; "full, delta, synthetic"; "check before, verify after — offline".

**Narration:** A chain is a directory of numbered packages. Packages are full, delta or synthetic. Check before a run, verify after, and a chain can be verified without the software that wrote it.
