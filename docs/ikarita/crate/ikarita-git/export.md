---
type: Part
title: "module ikarita-git::export"
description: "The export of a tree (13a, \"The export\"): the regular files of a commit, or of an index, written to a new temporary folder outside the repository, with each filter of the git configuration turned off, so that no program of the user runs and no network is used (D59)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-git`](../ikarita-git.md) › module `ikarita-git::export`

# module `ikarita-git::export`

- Kind: module
- Code: [`crates/git/src/export.rs`](../../../../crates/git/src/export.rs)

## What it does

> The export of a tree (13a, "The export"): the regular files of a
> commit, or of an index, written to a new temporary folder outside the
> repository, with each filter of the git configuration turned off, so
> that no program of the user runs and no network is used (D59). The
> hook (11a) and the change view (13a) both call it.

## Entry points and pages

None.

## Uses

- [module `ikarita-git::temp`](temp.md) · approximate · `use` line · [`crates/git/src/export.rs:11`](../../../../crates/git/src/export.rs#L11)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_git__export["module export"]:::this
  crate__ikarita_git__temp["module temp"]
  crate__ikarita_git__export -.-> crate__ikarita_git__temp
  classDef this stroke-width:3px
```
