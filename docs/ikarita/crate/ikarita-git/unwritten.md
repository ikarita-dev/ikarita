---
type: Part
title: "module ikarita-git::unwritten"
description: "Decides which files of a commit the export leaves empty, and gives their content from git when something asks for it."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-git`](../ikarita-git.md) › module `ikarita-git::unwritten`

# module `ikarita-git::unwritten`

- Kind: module
- Code: [`crates/git/src/unwritten.rs`](../../../../crates/git/src/unwritten.rs)

## What it does

The description file:

> Decides which files of a commit the export leaves empty, and gives their content from git when something asks for it.

Written by claude-code/claude-opus-5-6 on 2026-12-26, for commit 1e28fab.

The doc comment:

> The files that an export names and does not write (13a, "The files that
> are not written", D971): which of them git gives with the bytes of the
> commit as they are, and their content when something asks for it.

## Entry points and pages

None.

## Uses

- [module `ikarita-git::export`](export.md) · approximate · `use` line · [`crates/git/src/unwritten.rs:12`](../../../../crates/git/src/unwritten.rs#L12)
- [module `ikarita-git::temp`](temp.md) · approximate · `use` line · [`crates/git/src/unwritten.rs:10`](../../../../crates/git/src/unwritten.rs#L10)

Indirect: 5 more parts, through the parts above.

## Used by

- [module `ikarita-git::export`](export.md) · approximate · `use` line · [`crates/git/src/export.rs:17`](../../../../crates/git/src/export.rs#L17)
- [module `ikarita-git::filtered`](filtered.md) · approximate · `use` line · [`crates/git/src/filtered.rs:20`](../../../../crates/git/src/filtered.rs#L20)
- [module `ikarita-git::history`](history.md) · approximate · 1 relation of a part inside · [`crates/git/src/history/pass.rs:16`](../../../../crates/git/src/history/pass.rs#L16)
- [module `ikarita-git::working`](working.md) · approximate · `use` line · [`crates/git/src/working.rs:9`](../../../../crates/git/src/working.rs#L9)

Indirect: 5 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_git__export["module export"]
  crate__ikarita_git__filtered["module filtered"]
  crate__ikarita_git__history["module history"]
  crate__ikarita_git__temp["module temp"]
  crate__ikarita_git__unwritten["module unwritten"]:::this
  crate__ikarita_git__working["module working"]
  crate__ikarita_git__export -.-> crate__ikarita_git__unwritten
  crate__ikarita_git__filtered -.-> crate__ikarita_git__unwritten
  crate__ikarita_git__history -.-> crate__ikarita_git__unwritten
  crate__ikarita_git__unwritten -.-> crate__ikarita_git__export
  crate__ikarita_git__unwritten -.-> crate__ikarita_git__temp
  crate__ikarita_git__working -.-> crate__ikarita_git__unwritten
  classDef this stroke-width:3px
```
