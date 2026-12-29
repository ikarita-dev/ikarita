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
> that no program of the user runs and no network is used (D59). A file
> whose content the caller does not read is there with no content (D971).
> The hook (11a) and the change view (13a) both call it.

## Entry points and pages

None.

## Uses

- [module `ikarita-git::gitlinks`](gitlinks.md) · approximate · `use` line · [`crates/git/src/export.rs:14`](../../../../crates/git/src/export.rs#L14)
- [module `ikarita-git::programs`](programs.md) · approximate · `use` line, path in the code · [`crates/git/src/export.rs:15`](../../../../crates/git/src/export.rs#L15)
- [module `ikarita-git::temp`](temp.md) · approximate · `use` line · [`crates/git/src/export.rs:16`](../../../../crates/git/src/export.rs#L16)
- [module `ikarita-git::unwritten`](unwritten.md) · approximate · `use` line · [`crates/git/src/export.rs:17`](../../../../crates/git/src/export.rs#L17)

Indirect: 3 more parts, through the parts above.

## Used by

- [module `ikarita-git::ignored_files`](ignored_files.md) · approximate · `use` line, path in the code · [`crates/git/src/ignored_files.rs:7`](../../../../crates/git/src/ignored_files.rs#L7)
- [module `ikarita-git::unwritten`](unwritten.md) · approximate · `use` line · [`crates/git/src/unwritten.rs:12`](../../../../crates/git/src/unwritten.rs#L12)

Indirect: 7 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_git__export["module export"]:::this
  crate__ikarita_git__gitlinks["module gitlinks"]
  crate__ikarita_git__ignored_Ufiles["module ignored_files"]
  crate__ikarita_git__programs["module programs"]
  crate__ikarita_git__temp["module temp"]
  crate__ikarita_git__unwritten["module unwritten"]
  crate__ikarita_git__export -.-> crate__ikarita_git__gitlinks
  crate__ikarita_git__export -.-> crate__ikarita_git__programs
  crate__ikarita_git__export -.-> crate__ikarita_git__temp
  crate__ikarita_git__export -.-> crate__ikarita_git__unwritten
  crate__ikarita_git__ignored_Ufiles -.-> crate__ikarita_git__export
  crate__ikarita_git__unwritten -.-> crate__ikarita_git__export
  classDef this stroke-width:3px
```
