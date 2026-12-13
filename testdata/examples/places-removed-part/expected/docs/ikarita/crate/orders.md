---
type: Part
title: "crate orders"
description: "Takes the orders of the customers."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `orders`

# crate `orders`

- Kind: crate
- Output: library
- Code: [`crates/orders/src/lib.rs`](../../../crates/orders/src/lib.rs)

## What it does

> Takes the orders of the customers.

## Entry points and pages

None.

## Uses

- [crate `stock`](stock.md) · exact · Cargo dependency · [`crates/orders/Cargo.toml:8`](../../../crates/orders/Cargo.toml#L8)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__orders("crate orders · library"):::this
  crate__stock("crate stock · library")
  crate__orders --> crate__stock
  classDef this stroke-width:3px
```
