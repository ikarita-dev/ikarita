---
type: Part
title: "module xtask::view::kept"
description: "Says which views of the share service stay: each view of a version with a tag, unchanged, and the view of this build."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `xtask`](../../xtask.md) › [module `xtask::view`](../view.md) › module `xtask::view::kept`

# module `xtask::view::kept`

- Kind: module
- Code: [`xtask/src/view/kept.rs`](../../../../../xtask/src/view/kept.rs)

## What it does

The description file:

> Says which views of the share service stay: each view of a version with a tag, unchanged, and the view of this build. A view that was never published must go.

Written by claude-code/claude-opus-5-6 on 2026-12-30, for commit f3b0118.

The doc comment:

> `cargo xtask view --check` with no version (16a, D84): the check of each
> folder of `share-service/assets/v/`. The job `view` and `cargo xtask ci`
> run it.
>
> - A version with a tag is released. Its folder is there for always, with
>   the files of the tag: a share of this version opens with them.
> - A version with no tag was never published. Its folder can go, and it
>   can stay only when it is the view that this build makes.

## Entry points and pages

None.

## Uses

- [module `xtask::error`](../error.md) · approximate · `use` line, path in the code · [`xtask/src/view/kept.rs:17`](../../../../../xtask/src/view/kept.rs#L17)
- [module `xtask::git`](../git.md) · approximate · `use` line · [`xtask/src/view/kept.rs:18`](../../../../../xtask/src/view/kept.rs#L18)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__xtask__error["module error"]:::outside
  crate__xtask__git["module git"]:::outside
  crate__xtask__view__kept["module kept"]:::this
  crate__xtask__view__kept -.-> crate__xtask__error
  crate__xtask__view__kept -.-> crate__xtask__git
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
