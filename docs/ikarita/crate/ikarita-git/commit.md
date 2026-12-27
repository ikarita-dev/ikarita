---
type: Part
title: "module ikarita-git::commit"
description: "The commit of one file from the page (29c, \"Commit\"; D525): what stops it before git runs, the commit of only that path, and why git refused."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-git`](../ikarita-git.md) › module `ikarita-git::commit`

# module `ikarita-git::commit`

- Kind: module
- Code: [`crates/git/src/commit.rs`](../../../../crates/git/src/commit.rs)

## What it does

> The commit of one file from the page (29c, "Commit"; D525): what stops it before git runs, the commit of only that path, and why git refused.

## Entry points and pages

None.

## Uses

- [module `ikarita-git::history`](history.md) · approximate · `use` line · [`crates/git/src/commit.rs:6`](../../../../crates/git/src/commit.rs#L6)
- [module `ikarita-git::programs`](programs.md) · approximate · `use` line, path in the code · [`crates/git/src/commit.rs:7`](../../../../crates/git/src/commit.rs#L7)

Indirect: 3 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_git__commit["module commit"]:::this
  crate__ikarita_git__history["module history"]
  crate__ikarita_git__programs["module programs"]
  crate__ikarita_git__commit -.-> crate__ikarita_git__history
  crate__ikarita_git__commit -.-> crate__ikarita_git__programs
  classDef this stroke-width:3px
```
