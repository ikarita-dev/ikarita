---
type: Part
title: "module core::beta"
description: "The second set of shared words."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `core`](../core.md) › module `core::beta`

# module `core::beta`

- Kind: module
- Code: [`crates/core/src/beta.rs`](../../../../crates/core/src/beta.rs)

## What it does

> The second set of shared words.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [crate `tool-2`](../tool-2.md) · approximate · `use` line · [`crates/tool-2/src/lib.rs:3`](../../../../crates/tool-2/src/lib.rs#L3)
- [crate `tool-4`](../tool-4.md) · approximate · `use` line · [`crates/tool-4/src/lib.rs:3`](../../../../crates/tool-4/src/lib.rs#L3)
- [crate `tool-6`](../tool-6.md) · approximate · `use` line · [`crates/tool-6/src/lib.rs:3`](../../../../crates/tool-6/src/lib.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__tool_2("crate tool-2 · library"):::outside
  crate__tool_4("crate tool-4 · library"):::outside
  crate__tool_6("crate tool-6 · library"):::outside
  crate__core__beta["module beta"]:::this
  crate__tool_2 -.-> crate__core__beta
  crate__tool_4 -.-> crate__core__beta
  crate__tool_6 -.-> crate__core__beta
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
