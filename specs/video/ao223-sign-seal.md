---
lesson: ao223-sign-seal
title: "Sign, seal, encrypt — verifiable without a network"
---

# Sign, seal, encrypt — verifiable without a network

The video script of lesson ao223-sign-seal (course AO223). The facts are those of
pkgm/README.md §Signing and pkgm/docs/md/merkle-integrity.md. Each scene's `visual` block is what the video build draws; the
`at` numbers are the narration's sentences, counted from 1.

## 1. slide: Proof that travels with the data

**Shows:** The title "Sign, seal, encrypt" and the line "verifiable without a network".

**Narration:** A package can carry its own proof: who made it, that it is unchanged, and when it was made. And that proof can be checked years later, on a machine without a network.

```visual
layout: title
title: "Sign, seal, encrypt"
blocks:
- {type: lead, text: "verifiable without a network", at: 1}
- {type: pills, items: ["sign", "seal", "encrypt"], at: 2}
```

## 2. slide: Signing

**Shows:** A package signed with a key bound to a certificate chain.

**Narration:** Signing binds a package to a key, and the key to a certificate chain. Whoever verifies the signature knows which key signed, and through the chain, whose it is.

```visual
blocks:
- type: columns
  columns:
  - {head: "the package", lines: ["its Merkle root"], at: 1}
  - {head: "the signature", lines: ["a key", "bound to a certificate chain"], at: 2}
```

## 3. slide: Sealing for the long term

**Shows:** Stapled CRLs and an RFC 3161 timestamp in the package.

**Narration:** Sealing makes a signature verifiable after the certificates expire. The revocation lists of the time are stapled into the package, and a timestamp after RFC 3161 proves when it was signed. A verifier needs nothing from the network.

```visual
blocks:
- type: bullets
  items:
  - {text: "stapled revocation lists", at: 1}
  - {text: "an RFC 3161 timestamp", at: 2}
  - {text: "no network needed to verify", at: 3}
```

## 4. slide: One pass to verify

**Shows:** A verify over a chain: integrity and signatures together.

**Narration:** Verification checks integrity and signatures in one pass over a chain: every package's Merkle root against its contents, and every signature against its chain and seal.

```visual
blocks:
- {type: statement, text: "Integrity and signatures — one pass over the chain.", at: 1}
```

## 5. slide: What to remember

**Shows:** Three lines.

**Narration:** To remember: signing binds a package to a certificate chain. Sealing keeps it verifiable without a network. And one pass verifies integrity and signatures.

```visual
blocks:
- type: bullets
  items:
  - {text: "sign: a key bound to a certificate chain", at: 2}
  - {text: "seal: revocation lists and a timestamp", at: 3}
  - {text: "verify: one pass", at: 4}
```
