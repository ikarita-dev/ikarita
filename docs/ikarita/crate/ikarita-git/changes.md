---
type: Part
title: "module ikarita-git::changes"
description: "The calls of the rule of the descriptions (10b, 11a, D341): the commit of a base, the paths that a change touches, and the hunks of one file."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-git`](../ikarita-git.md) › module `ikarita-git::changes`

# module `ikarita-git::changes`

- Kind: module
- Code: [`crates/git/src/changes.rs`](../../../../crates/git/src/changes.rs)

## What it does

> The calls of the rule of the descriptions (10b, 11a, D341): the commit
> of a base, the paths that a change touches, and the hunks of one file.
> The change goes from a commit to the working folder (`map`, `check`)
> or to the index of the environment (the hook `pre-commit`).
>
> Each call names the options that its output needs (`--no-renames`,
> `--no-relative`, `--no-ext-diff`, `--no-textconv`, `--no-color`), so a
> setting of the person changes nothing. With `-z`, git never quotes a
> path.

## Entry points and pages

None.

## Uses

- [module `ikarita-git::history`](history.md) · approximate · `use` line · [`crates/git/src/changes.rs:13`](../../../../crates/git/src/changes.rs#L13)

Indirect: 5 more parts, through the parts above.

## Used by

- [module `ikarita-git::history`](history.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/git/src/history.rs:28`](../../../../crates/git/src/history.rs#L28)
- [module `ikarita-git::renames`](renames.md) · approximate · `use` line, path in the code · [`crates/git/src/renames.rs:5`](../../../../crates/git/src/renames.rs#L5)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_git__changes["module changes"]:::this
  crate__ikarita_git__history["module history"]
  crate__ikarita_git__renames["module renames"]
  crate__ikarita_git__changes -.-> crate__ikarita_git__history
  crate__ikarita_git__history -.-> crate__ikarita_git__changes
  crate__ikarita_git__renames -.-> crate__ikarita_git__changes
  classDef this stroke-width:3px
```
