---
type: Part
title: "module xtask::docs"
description: "Writes the help of each command, from the program, into the page Commands of the Docs, so that nobody copies it by hand."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `xtask`](../xtask.md) › module `xtask::docs`

# module `xtask::docs`

- Kind: module
- Code: [`xtask/src/docs.rs`](../../../../xtask/src/docs.rs)

## What it does

The description file:

> Writes the help of each command, from the program, into the page Commands of the Docs, so that nobody copies it by hand.

Written by claude-code/claude-opus-5-6 on 2026-12-29, for commit 1aa7897.

The doc comment:

> The task `docs --write` (39a): the page Commands of the Docs shows the
> help of each command word for word, so this task writes it there from
> the program. The test `tests/site.rs` fails when the page is old.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`xtask/src/docs.rs:8`](../../../../xtask/src/docs.rs#L8)
- [module `xtask::error`](error.md) · approximate · `use` line, path in the code · [`xtask/src/docs.rs:10`](../../../../xtask/src/docs.rs#L10)
- [module `xtask::view`](view.md) · approximate · path in the code · [`xtask/src/docs.rs:84`](../../../../xtask/src/docs.rs#L84)

Indirect: 4 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__xtask__docs["module docs"]:::this
  crate__xtask__error["module error"]
  crate__xtask__view["module view"]
  crate__xtask__docs -.-> crate__ikarita_model
  crate__xtask__docs -.-> crate__xtask__error
  crate__xtask__docs -.-> crate__xtask__view
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
