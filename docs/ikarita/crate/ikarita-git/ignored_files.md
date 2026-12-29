---
type: Part
title: "module ikarita-git::ignored_files"
description: "Asks git for the files that it ignores and whose names a list of patterns gives, for the note of map and open about routes and tables."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-git`](../ikarita-git.md) › module `ikarita-git::ignored_files`

# module `ikarita-git::ignored_files`

- Kind: module
- Code: [`crates/git/src/ignored_files.rs`](../../../../crates/git/src/ignored_files.rs)

## What it does

The description file:

> Asks git for the files that it ignores and whose names a list of patterns gives, for the note of map and open about routes and tables.

Written by claude-code/claude-opus-5-6 on 2026-12-29, for commit 8fab62d.

The doc comment:

> The files on the disk that git ignores, for the note of `map` and `open`
> (39d).

## Entry points and pages

None.

## Uses

- [module `ikarita-git::export`](export.md) · approximate · `use` line, path in the code · [`crates/git/src/ignored_files.rs:7`](../../../../crates/git/src/ignored_files.rs#L7)
- [module `ikarita-git::history`](history.md) · approximate · `use` line · [`crates/git/src/ignored_files.rs:6`](../../../../crates/git/src/ignored_files.rs#L6)

Indirect: 6 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_git__export["module export"]
  crate__ikarita_git__history["module history"]
  crate__ikarita_git__ignored_Ufiles["module ignored_files"]:::this
  crate__ikarita_git__ignored_Ufiles -.-> crate__ikarita_git__export
  crate__ikarita_git__ignored_Ufiles -.-> crate__ikarita_git__history
  classDef this stroke-width:3px
```
