---
type: Part
title: "module ikarita-git::index"
description: "The calls on an index (11a, 11d): the fast path of the hook, the tree of an index, the paths that the tool adds, the unmerged paths, and the repair of the index after `git commit <paths>`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-git`](../ikarita-git.md) › module `ikarita-git::index`

# module `ikarita-git::index`

- Kind: module
- Code: [`crates/git/src/index.rs`](../../../../crates/git/src/index.rs)

## What it does

> The calls on an index (11a, 11d): the fast path of the hook, the tree
> of an index, the paths that the tool adds, the unmerged paths, and the
> repair of the index after `git commit <paths>`. Each call that names an
> index of the tool sets `GIT_INDEX_FILE` to it; else the index is the
> one of the environment, as git gave it.

## Entry points and pages

None.

## Uses

- [module `ikarita-git::programs`](programs.md) · approximate · `use` line, path in the code · [`crates/git/src/index.rs:11`](../../../../crates/git/src/index.rs#L11)
- [module `ikarita-git::temp`](temp.md) · approximate · `use` line · [`crates/git/src/index.rs:12`](../../../../crates/git/src/index.rs#L12)

## Used by

- [module `ikarita-git::filtered`](filtered.md) · approximate · `use` line · [`crates/git/src/filtered.rs:16`](../../../../crates/git/src/filtered.rs#L16)
- [module `ikarita-git::working`](working.md) · approximate · `use` line · [`crates/git/src/working.rs:7`](../../../../crates/git/src/working.rs#L7)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_git__filtered["module filtered"]
  crate__ikarita_git___T69ndex["module index"]:::this
  crate__ikarita_git__programs["module programs"]
  crate__ikarita_git__temp["module temp"]
  crate__ikarita_git__working["module working"]
  crate__ikarita_git__filtered -.-> crate__ikarita_git___T69ndex
  crate__ikarita_git___T69ndex -.-> crate__ikarita_git__programs
  crate__ikarita_git___T69ndex -.-> crate__ikarita_git__temp
  crate__ikarita_git__working -.-> crate__ikarita_git___T69ndex
  classDef this stroke-width:3px
```
