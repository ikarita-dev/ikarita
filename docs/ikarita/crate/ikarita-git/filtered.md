---
type: Part
title: "module ikarita-git::filtered"
description: "The files under a clean filter (Git LFS, a line-end filter) in a comparison with the working folder (13a, D1079)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-git`](../ikarita-git.md) › module `ikarita-git::filtered`

# module `ikarita-git::filtered`

- Kind: module
- Code: [`crates/git/src/filtered.rs`](../../../../crates/git/src/filtered.rs)

## What it does

> The files under a clean filter (Git LFS, a line-end filter) in a
> comparison with the working folder (13a, D1079). No filter runs, so git
> compares the bytes of such a file when its time does not prove that it is
> the same, and names it as changed. That is each file with the time of the
> index, for example after a clone. The size, the time and the other values
> of the file in the index decide for these files.

## Entry points and pages

None.

## Uses

- [module `ikarita-git::index`](~69ndex.md) · approximate · `use` line · [`crates/git/src/filtered.rs:16`](../../../../crates/git/src/filtered.rs#L16)
- [module `ikarita-git::programs`](programs.md) · approximate · `use` line, path in the code · [`crates/git/src/filtered.rs:17`](../../../../crates/git/src/filtered.rs#L17)
- [module `ikarita-git::reading`](reading.md) · approximate · `use` line · [`crates/git/src/filtered.rs:18`](../../../../crates/git/src/filtered.rs#L18)
- [module `ikarita-git::temp`](temp.md) · approximate · `use` line · [`crates/git/src/filtered.rs:19`](../../../../crates/git/src/filtered.rs#L19)
- [module `ikarita-git::unwritten`](unwritten.md) · approximate · `use` line · [`crates/git/src/filtered.rs:20`](../../../../crates/git/src/filtered.rs#L20)

Indirect: 4 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_git__filtered["module filtered"]:::this
  crate__ikarita_git___T69ndex["module index"]
  crate__ikarita_git__programs["module programs"]
  crate__ikarita_git__reading["module reading"]
  crate__ikarita_git__temp["module temp"]
  crate__ikarita_git__unwritten["module unwritten"]
  crate__ikarita_git__filtered -.-> crate__ikarita_git___T69ndex
  crate__ikarita_git__filtered -.-> crate__ikarita_git__programs
  crate__ikarita_git__filtered -.-> crate__ikarita_git__reading
  crate__ikarita_git__filtered -.-> crate__ikarita_git__temp
  crate__ikarita_git__filtered -.-> crate__ikarita_git__unwritten
  classDef this stroke-width:3px
```
