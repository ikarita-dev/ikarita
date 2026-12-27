---
type: Part
title: "module ikarita-git::working"
description: "Gives the blob of a file of the working folder, so that the change sees a changed picture and reads no picture that is the same."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-git`](../ikarita-git.md) › module `ikarita-git::working`

# module `ikarita-git::working`

- Kind: module
- Code: [`crates/git/src/working.rs`](../../../../crates/git/src/working.rs)

## What it does

The description file:

> Gives the blob of a file of the working folder, so that the change sees a changed picture and reads no picture that is the same.

Written by claude-code/claude-opus-5-6 on 2026-12-26, for commit 1e28fab. The code changed after this text.

The doc comment:

> The blob of a file of the working folder, to compare it with the one of a
> commit without a read of the file (07a, D971).

## Entry points and pages

None.

## Uses

- [module `ikarita-git::index`](~69ndex.md) · approximate · `use` line · [`crates/git/src/working.rs:7`](../../../../crates/git/src/working.rs#L7)
- [module `ikarita-git::programs`](programs.md) · approximate · `use` line, path in the code · [`crates/git/src/working.rs:8`](../../../../crates/git/src/working.rs#L8)
- [module `ikarita-git::unwritten`](unwritten.md) · approximate · `use` line · [`crates/git/src/working.rs:9`](../../../../crates/git/src/working.rs#L9)

Indirect: 2 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_git___T69ndex["module index"]
  crate__ikarita_git__programs["module programs"]
  crate__ikarita_git__unwritten["module unwritten"]
  crate__ikarita_git__working["module working"]:::this
  crate__ikarita_git__working -.-> crate__ikarita_git___T69ndex
  crate__ikarita_git__working -.-> crate__ikarita_git__programs
  crate__ikarita_git__working -.-> crate__ikarita_git__unwritten
  classDef this stroke-width:3px
```
