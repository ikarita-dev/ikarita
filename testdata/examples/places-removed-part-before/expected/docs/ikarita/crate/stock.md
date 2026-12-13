---
type: Part
title: "crate stock"
description: "Keeps the count of each item."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `stock`

# crate `stock`

- Kind: crate
- Output: library
- Code: [`crates/stock/src/lib.rs`](../../../crates/stock/src/lib.rs)

## What it does

> Keeps the count of each item.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [crate `orders`](orders.md) · exact · Cargo dependency · [`crates/orders/Cargo.toml:8`](../../../crates/orders/Cargo.toml#L8)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__orders("crate orders · library")
  crate__stock("crate stock · library"):::this
  crate__orders --> crate__stock
  classDef this stroke-width:3px
```
