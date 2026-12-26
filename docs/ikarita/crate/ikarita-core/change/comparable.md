---
type: Part
title: "module ikarita-core::change::comparable"
description: "Keeps the changes that only a broken manifest makes out of the view Change."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::change`](../change.md) › module `ikarita-core::change::comparable`

# module `ikarita-core::change::comparable`

- Kind: module
- Code: [`crates/core/src/change/comparable.rs`](../../../../../crates/core/src/change/comparable.rs)

## What it does

The description file:

> Keeps the changes that only a broken manifest makes out of the view Change. It gives the compared map the parts that a file that cannot be read hides in one of the two maps.

Written by claude-code/claude-opus-5-6 on 2026-12-26, for commit 9625c8f.

The doc comment:

> The compared map without the changes that only a file that cannot be read
> makes (07c, D1013): a part that one of the two maps lacks because of such
> a file is not new, and nobody removed it.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/change/comparable.rs:8`](../../../../../crates/core/src/change/comparable.rs#L8)
- [module `ikarita-core::build`](../build.md) · approximate · `use` line · [`crates/core/src/change/comparable.rs:10`](../../../../../crates/core/src/change/comparable.rs#L10)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__build["module build"]:::outside
  crate__ikarita_core__change__comparable["module comparable"]:::this
  crate__ikarita_core__change__comparable -.-> crate__ikarita_model
  crate__ikarita_core__change__comparable -.-> crate__ikarita_core__build
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
