---
type: Part
title: "module ikarita-git::gitlinks"
description: "The gitlinks of the index (`git ls-files --stage`), for the safety rule of the map folder (09a, step 1): a submodule at a path in any letter case, also one that is not checked out, whose folder is empty."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-git`](../ikarita-git.md) › module `ikarita-git::gitlinks`

# module `ikarita-git::gitlinks`

- Kind: module
- Code: [`crates/git/src/gitlinks.rs`](../../../../crates/git/src/gitlinks.rs)

## What it does

> The gitlinks of the index (`git ls-files --stage`), for the safety
> rule of the map folder (09a, step 1): a submodule at a path in any
> letter case, also one that is not checked out, whose folder is empty.

## Entry points and pages

None.

## Uses

- [module `ikarita-git::history`](history.md) · approximate · `use` line · [`crates/git/src/gitlinks.rs:7`](../../../../crates/git/src/gitlinks.rs#L7)

Indirect: 2 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_git__gitlinks["module gitlinks"]:::this
  crate__ikarita_git__history["module history"]
  crate__ikarita_git__gitlinks -.-> crate__ikarita_git__history
  classDef this stroke-width:3px
```
