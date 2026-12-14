---
type: Part
title: "module ikarita-git::replace"
description: "The replacement of `HEAD` with a tree (11a, \"Replacing HEAD with a tree\"; D120): the same parents, the same message byte for byte, the same author, and a signature again when the commit had one."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-git`](../ikarita-git.md) › module `ikarita-git::replace`

# module `ikarita-git::replace`

- Kind: module
- Code: [`crates/git/src/replace.rs`](../../../../crates/git/src/replace.rs)

## What it does

> The replacement of `HEAD` with a tree (11a, "Replacing HEAD with a
> tree"; D120): the same parents, the same message byte for byte, the
> same author, and a signature again when the commit had one. It uses
> plumbing, so that no other hook runs.

## Entry points and pages

None.

## Uses

- [module `ikarita-git::temp`](temp.md) · approximate · `use` line · [`crates/git/src/replace.rs:11`](../../../../crates/git/src/replace.rs#L11)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_git__replace["module replace"]:::this
  crate__ikarita_git__temp["module temp"]
  crate__ikarita_git__replace -.-> crate__ikarita_git__temp
  classDef this stroke-width:3px
```
