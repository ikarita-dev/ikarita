---
type: Part
title: "module ikarita-core::tree::entries"
description: "Holds what git gives for the list \"Parts\": each path with its change, in folders with the order of GitHub."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::tree`](../tree.md) › module `ikarita-core::tree::entries`

# module `ikarita-core::tree::entries`

- Kind: module
- Code: [`crates/core/src/tree/entries.rs`](../../../../../crates/core/src/tree/entries.rs)

## What it does

The description file:

> Holds what git gives for the list "Parts": each path with its change, in folders with the order of GitHub.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 94e2196.

The doc comment:

> What git gives for the list "Parts", and its folders in the order of the
> file list of GitHub (12d, D750).

## Entry points and pages

None.

## Uses

- [module `ikarita-core::tree::sums`](sums.md) · approximate · `use` line · [`crates/core/src/tree/entries.rs:6`](../../../../../crates/core/src/tree/entries.rs#L6)

Indirect: 2 more parts, through the parts above.

## Used by

- [module `ikarita-core::tree::rows`](rows.md) · approximate · `use` line, path in the code · [`crates/core/src/tree/rows.rs:9`](../../../../../crates/core/src/tree/rows.rs#L9)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__tree__entries["module entries"]:::this
  crate__ikarita_core__tree__rows["module rows"]
  crate__ikarita_core__tree__sums["module sums"]
  crate__ikarita_core__tree__entries -.-> crate__ikarita_core__tree__sums
  crate__ikarita_core__tree__rows -.-> crate__ikarita_core__tree__entries
  classDef this stroke-width:3px
```
