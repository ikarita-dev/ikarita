---
type: Part
title: "module ikarita-git::history::pass"
description: "One pass over the history (13b, \"One pass for many ages\"): the commits before `HEAD`, the files that each one changes against each parent, the hunks of some of these changes, and the number of lines of a file."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-git`](../../ikarita-git.md) › [module `ikarita-git::history`](../history.md) › module `ikarita-git::history::pass`

# module `ikarita-git::history::pass`

- Kind: module
- Code: [`crates/git/src/history/pass.rs`](../../../../../crates/git/src/history/pass.rs)

## What it does

> One pass over the history (13b, "One pass for many ages"): the commits
> before `HEAD`, the files that each one changes against each parent, the
> hunks of some of these changes, and the number of lines of a file. A few
> calls of git in place of two for each part.

## Entry points and pages

None.

## Uses

- [module `ikarita-git::changes`](../changes.md) · approximate · `use` line · [`crates/git/src/history/pass.rs:15`](../../../../../crates/git/src/history/pass.rs#L15)
- [module `ikarita-git::unwritten`](../unwritten.md) · approximate · `use` line · [`crates/git/src/history/pass.rs:16`](../../../../../crates/git/src/history/pass.rs#L16)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_git__changes["module changes"]:::outside
  crate__ikarita_git__history__pass["module pass"]:::this
  crate__ikarita_git__unwritten["module unwritten"]:::outside
  crate__ikarita_git__history__pass -.-> crate__ikarita_git__changes
  crate__ikarita_git__history__pass -.-> crate__ikarita_git__unwritten
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__ikarita_git__history__pass ["module pass"]
    crate__ikarita_git__history__pass__patch["module patch"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-git::history::pass::patch`](pass/patch.md) · The hunk headers in the text of a patch of many commits (13b). · uses 0, used by 0
