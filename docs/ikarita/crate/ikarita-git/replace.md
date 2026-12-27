---
type: Part
title: "module ikarita-git::replace"
description: "The replacement of `HEAD` with a tree (11e; D120, D160): the same parents, the same message byte for byte, the same author and committer, and a signature again with the same key when the commit had one."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-git`](../ikarita-git.md) › module `ikarita-git::replace`

# module `ikarita-git::replace`

- Kind: module
- Code: [`crates/git/src/replace.rs`](../../../../crates/git/src/replace.rs)

## What it does

> The replacement of `HEAD` with a tree (11e; D120, D160): the same
> parents, the same message byte for byte, the same author and
> committer, and a signature again with the same key when the commit had
> one. The new commit differs from the old one only in its tree and its
> signature. It uses plumbing, so that no other hook runs.

## Entry points and pages

None.

## Uses

- [module `ikarita-git::programs`](programs.md) · approximate · `use` line, path in the code · [`crates/git/src/replace.rs:21`](../../../../crates/git/src/replace.rs#L21)
- [module `ikarita-git::temp`](temp.md) · approximate · `use` line · [`crates/git/src/replace.rs:22`](../../../../crates/git/src/replace.rs#L22)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_git__programs["module programs"]
  crate__ikarita_git__replace["module replace"]:::this
  crate__ikarita_git__temp["module temp"]
  crate__ikarita_git__replace -.-> crate__ikarita_git__programs
  crate__ikarita_git__replace -.-> crate__ikarita_git__temp
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__ikarita_git__replace ["module replace"]
    crate__ikarita_git__replace__object["module object"]
    crate__ikarita_git__replace__signature["module signature"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-git::replace::object`](replace/object.md) · The bytes of a commit object (`git cat-file commit`): its headers, its message, an identity line and the signature. · uses 0, used by 0
- [module `ikarita-git::replace::signature`](replace/signature.md) · The key of the signature of a commit (11e, "The signature"): the issuer of an OpenPGP signature, or the public key in an SSH signature. · uses 0, used by 0
