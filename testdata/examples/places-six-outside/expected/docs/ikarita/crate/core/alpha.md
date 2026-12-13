---
type: Part
title: "module core::alpha"
description: "The first set of shared words."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `core`](../core.md) › module `core::alpha`

# module `core::alpha`

- Kind: module
- Code: [`crates/core/src/alpha.rs`](../../../../crates/core/src/alpha.rs)

## What it does

> The first set of shared words.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [crate `tool-1`](../tool-1.md) · approximate · `use` line · [`crates/tool-1/src/lib.rs:3`](../../../../crates/tool-1/src/lib.rs#L3)
- [crate `tool-3`](../tool-3.md) · approximate · `use` line · [`crates/tool-3/src/lib.rs:3`](../../../../crates/tool-3/src/lib.rs#L3)
- [crate `tool-5`](../tool-5.md) · approximate · `use` line · [`crates/tool-5/src/lib.rs:3`](../../../../crates/tool-5/src/lib.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__tool_1("crate tool-1 · library"):::outside
  crate__tool_3("crate tool-3 · library"):::outside
  crate__tool_5("crate tool-5 · library"):::outside
  crate__core__alpha["module alpha"]:::this
  crate__tool_1 -.-> crate__core__alpha
  crate__tool_3 -.-> crate__core__alpha
  crate__tool_5 -.-> crate__core__alpha
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
