---
type: Part
title: "module ikarita-core::tree::words"
description: "Holds the words of the reasons, and says what a file is by its name."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::tree`](../tree.md) › module `ikarita-core::tree::words`

# module `ikarita-core::tree::words`

- Kind: module
- Code: [`crates/core/src/tree/words.rs`](../../../../../crates/core/src/tree/words.rs)

## What it does

The description file:

> Holds the words of the reasons, and says what a file is by its name.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 94e2196. The code changed after this text.

The doc comment:

> The words of the reasons (12d, "The reasons"), and what a file is by
> its name.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/tree/words.rs:4`](../../../../../crates/core/src/tree/words.rs#L4)

## Used by

- [module `ikarita-core::tree::reasons`](reasons.md) · approximate · `use` line · [`crates/core/src/tree/reasons.rs:10`](../../../../../crates/core/src/tree/reasons.rs#L10)
- [module `ikarita-core::tree::rows`](rows.md) · approximate · `use` line · [`crates/core/src/tree/rows.rs:12`](../../../../../crates/core/src/tree/rows.rs#L12)
- [module `ikarita-core::tree::sums`](sums.md) · approximate · `use` line · [`crates/core/src/tree/sums.rs:7`](../../../../../crates/core/src/tree/sums.rs#L7)
- [module `ikarita-core::tree::tops`](tops.md) · approximate · `use` line · [`crates/core/src/tree/tops.rs:5`](../../../../../crates/core/src/tree/tops.rs#L5)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__tree__reasons["module reasons"]
  crate__ikarita_core__tree__rows["module rows"]
  crate__ikarita_core__tree__sums["module sums"]
  crate__ikarita_core__tree__tops["module tops"]
  crate__ikarita_core__tree__words["module words"]:::this
  crate__ikarita_core__tree__reasons -.-> crate__ikarita_core__tree__words
  crate__ikarita_core__tree__rows -.-> crate__ikarita_core__tree__words
  crate__ikarita_core__tree__sums -.-> crate__ikarita_core__tree__words
  crate__ikarita_core__tree__tops -.-> crate__ikarita_core__tree__words
  crate__ikarita_core__tree__words -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
