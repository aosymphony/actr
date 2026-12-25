---
lesson: ao221-bootstrap
title: "A bare node — the platform, then the GUI, then the products"
---

# A bare node — the platform, then the GUI, then the products

The video script of lesson ao221-bootstrap (course AO221). The facts are those of
ao/docs/md/bare-node-bootstrap.md. Each scene's `visual` block is what the video build draws; the
`at` numbers are the narration's sentences, counted from 1.

## 1. slide: From nothing to a running estate

**Shows:** The title "A bare node" and three steps: the platform, the GUI, the products.

**Narration:** This lesson starts on a node where nothing of AO is installed. Three steps bring it up: first the platform, the ao family; then the GUI; then the product families you need.

```visual
layout: title
title: "A bare node"
blocks:
- {type: lead, text: "the platform → the GUI → the products", at: 1}
- {type: pills, items: ["ao", "guip", "products"], at: 2}
```

## 2. slide: One line

**Shows:** The one-line install: fetch the installer and run it; it clones the ao family, installs the platform and the GUI, and verifies.

**Narration:** The platform comes with one line: fetch the installer and run it. Because the repositories are private, the fetch needs a credential. The installer clones the ao family, installs the platform and the GUI, and verifies the result. Options set the install directory, the data directory and further families to install.

```visual
blocks:
- {type: code, lines: [{text: "fetch deploy/bootstrap.sh  |  bash", at: 1}]}
- {type: pills, items: ["clone ao", "install the platform and the GUI", verify], at: 3}
- {type: note, text: "--home · --data · --with <family>", at: 4}
```

## 3. slide: The toolchain is the installer's

**Shows:** A Rust toolchain at the pinned version, managed by rustup, under the account that runs the install — never root.

**Narration:** Binaries are built on the node, not shipped. So two things must exist first: read access to the repositories, and a Rust toolchain at the pinned version. The toolchain belongs to the account that runs the install, because the install builds as that user. The installer adds rustup only when asked, and never as root.

```visual
blocks:
- type: columns
  columns:
  - {head: "needed first", lines: ["read access to the repositories", "Rust at the pinned version"], at: 1}
  - {head: "whose", lines: ["the account that runs the install", "rustup only when asked — never as root"], at: 2}
```

## 4. slide: Then the products

**Shows:** aoex install with the product families, then aoex verify.

**Narration:** With the platform and the GUI in place, the products follow: aoex install with the families you need, and aoex verify to check each one against its manifest. From here on, every family has its GUI window.

```visual
blocks:
- {type: code, lines: [{text: "aoex install --family prot", at: 1}, {text: "aoex verify --family prot", at: 1}]}
- {type: statement, text: "Install, then verify — every family the same way.", at: 2}
```

## 5. slide: What to remember

**Shows:** Three lines.

**Narration:** To remember: one line brings the platform and the GUI. The toolchain is pinned and belongs to the installing account. And the products follow with install and verify.

```visual
blocks:
- type: bullets
  items:
  - {text: "one line: the platform and the GUI", at: 2}
  - {text: "the pinned toolchain belongs to the installer", at: 3}
  - {text: "then: aoex install · aoex verify", at: 4}
```
