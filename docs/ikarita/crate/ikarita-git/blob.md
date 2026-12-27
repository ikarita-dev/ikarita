---
type: Part
title: "module ikarita-git::blob"
description: "The blob of one path in an index (11c, \"The versions\"): the hook changes the line of the version of the CI job file in the index, and never runs `git add` on it, so an unstaged edit stays unstaged."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-git`](../ikarita-git.md) › module `ikarita-git::blob`

# module `ikarita-git::blob`

- Kind: module
- Code: [`crates/git/src/blob.rs`](../../../../crates/git/src/blob.rs)

## What it does

> The blob of one path in an index (11c, "The versions"): the hook
> changes the line of the version of the CI job file in the index, and
> never runs `git add` on it, so an unstaged edit stays unstaged.

## Entry points and pages

None.

## Uses

- [module `ikarita-git::programs`](programs.md) · approximate · `use` line, path in the code · [`crates/git/src/blob.rs:8`](../../../../crates/git/src/blob.rs#L8)
- [module `ikarita-git::temp`](temp.md) · approximate · `use` line · [`crates/git/src/blob.rs:9`](../../../../crates/git/src/blob.rs#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_git__blob["module blob"]:::this
  crate__ikarita_git__programs["module programs"]
  crate__ikarita_git__temp["module temp"]
  crate__ikarita_git__blob -.-> crate__ikarita_git__programs
  crate__ikarita_git__blob -.-> crate__ikarita_git__temp
  classDef this stroke-width:3px
```
