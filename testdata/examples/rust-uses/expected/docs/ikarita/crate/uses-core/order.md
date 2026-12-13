---
type: Part
title: "module uses-core::order"
description: "An order and its state."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `uses-core`](../uses-core.md) › module `uses-core::order`

# module `uses-core::order`

- Kind: module
- Code: [`crates/uses-core/src/order.rs`](../../../../crates/uses-core/src/order.rs)

## What it does

> An order and its state.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [crate `uses-app`](../uses-app.md) · approximate · 2 relations of parts inside · [`crates/uses-app/src/api.rs:14`](../../../../crates/uses-app/src/api.rs#L14)
- [crate `uses-old`](../uses-old.md) · approximate · 1 relation of a part inside · [`crates/uses-old/src/report.rs:3`](../../../../crates/uses-old/src/report.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__uses_app("crate uses-app · library, binary"):::outside
  crate__uses_old("crate uses-old · library"):::outside
  crate__uses_core__order["module order"]:::this
  crate__uses_app -.-> crate__uses_core__order
  crate__uses_old -.-> crate__uses_core__order
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
