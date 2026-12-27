---
type: Part
title: "module ikarita-git::renames"
description: "The renames between `HEAD` and the index or the working folder (29a, \"Moves and removals\"): the entry of a description file follows its part."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-git`](../ikarita-git.md) › module `ikarita-git::renames`

# module `ikarita-git::renames`

- Kind: module
- Code: [`crates/git/src/renames.rs`](../../../../crates/git/src/renames.rs)

## What it does

> The renames between `HEAD` and the index or the working folder (29a, "Moves and removals"): the entry of a description file follows its part.

## Entry points and pages

None.

## Uses

- [module `ikarita-git::changes`](changes.md) · approximate · `use` line, path in the code · [`crates/git/src/renames.rs:5`](../../../../crates/git/src/renames.rs#L5)
- [module `ikarita-git::programs`](programs.md) · approximate · `use` line, path in the code · [`crates/git/src/renames.rs:6`](../../../../crates/git/src/renames.rs#L6)

Indirect: 3 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_git__changes["module changes"]
  crate__ikarita_git__programs["module programs"]
  crate__ikarita_git__renames["module renames"]:::this
  crate__ikarita_git__renames -.-> crate__ikarita_git__changes
  crate__ikarita_git__renames -.-> crate__ikarita_git__programs
  classDef this stroke-width:3px
```
