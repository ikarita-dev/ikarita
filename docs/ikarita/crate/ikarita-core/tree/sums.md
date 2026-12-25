---
type: Part
title: "module ikarita-core::tree::sums"
description: "Counts the reasons of the files of a folder and gives the reason of the folder, for example CI for .github/ with a workflow."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::tree`](../tree.md) › module `ikarita-core::tree::sums`

# module `ikarita-core::tree::sums`

- Kind: module
- Code: [`crates/core/src/tree/sums.rs`](../../../../../crates/core/src/tree/sums.rs)

## What it does

The description file:

> Counts the reasons of the files of a folder and gives the reason of the folder, for example CI for .github/ with a workflow.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit a90815d. The code changed after this text.

The doc comment:

> What the files of a folder say together (12d, "The reasons").

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/tree/sums.rs:5`](../../../../../crates/core/src/tree/sums.rs#L5)
- [module `ikarita-core::tree::words`](words.md) · approximate · `use` line · [`crates/core/src/tree/sums.rs:7`](../../../../../crates/core/src/tree/sums.rs#L7)

## Used by

- [module `ikarita-core::tree::entries`](entries.md) · approximate · `use` line · [`crates/core/src/tree/entries.rs:6`](../../../../../crates/core/src/tree/entries.rs#L6)
- [module `ikarita-core::tree::rows`](rows.md) · approximate · `use` line, path in the code · [`crates/core/src/tree/rows.rs:11`](../../../../../crates/core/src/tree/rows.rs#L11)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__tree__entries["module entries"]
  crate__ikarita_core__tree__rows["module rows"]
  crate__ikarita_core__tree__sums["module sums"]:::this
  crate__ikarita_core__tree__words["module words"]
  crate__ikarita_core__tree__entries -.-> crate__ikarita_core__tree__sums
  crate__ikarita_core__tree__rows -.-> crate__ikarita_core__tree__sums
  crate__ikarita_core__tree__sums -.-> crate__ikarita_model
  crate__ikarita_core__tree__sums -.-> crate__ikarita_core__tree__words
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
