---
type: Part
title: "module ikarita-git::reading"
description: "Compares the working folder with a commit and leaves the git index of the person as it is."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-git`](../ikarita-git.md) › module `ikarita-git::reading`

# module `ikarita-git::reading`

- Kind: module
- Code: [`crates/git/src/reading.rs`](../../../../crates/git/src/reading.rs)

## What it does

The description file:

> Compares the working folder with a commit and leaves the git index of the person as it is. It gives git a copy of the index to read, because git diff can write the index.

Written by claude-code/claude-opus-5-6 on 2026-12-27, for commit 0406376. The code changed after this text.

The doc comment:

> The calls that only read keep the index of the person (13a). `git diff`
> writes the index when a file has a new time and the same content, in each
> version of git and also with `GIT_OPTIONAL_LOCKS=0`; it then holds
> `index.lock`, and a `git add` of the person at that moment fails. With
> `diff.autoRefreshIndex=false` it writes nothing, but it names such a file
> as changed. So the call reads a copy of the index.

## Entry points and pages

None.

## Uses

- [module `ikarita-git::programs`](programs.md) · approximate · `use` line, path in the code · [`crates/git/src/reading.rs:14`](../../../../crates/git/src/reading.rs#L14)
- [module `ikarita-git::temp`](temp.md) · approximate · `use` line · [`crates/git/src/reading.rs:15`](../../../../crates/git/src/reading.rs#L15)

## Used by

- [module `ikarita-git::filtered`](filtered.md) · approximate · `use` line · [`crates/git/src/filtered.rs:18`](../../../../crates/git/src/filtered.rs#L18)
- [module `ikarita-git::history`](history.md) · approximate · `use` line · [`crates/git/src/history.rs:30`](../../../../crates/git/src/history.rs#L30)

Indirect: 8 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_git__filtered["module filtered"]
  crate__ikarita_git__history["module history"]
  crate__ikarita_git__programs["module programs"]
  crate__ikarita_git__reading["module reading"]:::this
  crate__ikarita_git__temp["module temp"]
  crate__ikarita_git__filtered -.-> crate__ikarita_git__reading
  crate__ikarita_git__history -.-> crate__ikarita_git__reading
  crate__ikarita_git__reading -.-> crate__ikarita_git__programs
  crate__ikarita_git__reading -.-> crate__ikarita_git__temp
  classDef this stroke-width:3px
```
