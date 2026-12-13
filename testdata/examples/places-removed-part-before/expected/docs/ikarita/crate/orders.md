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

- [crate `old-reports`](old-reports.md) · exact · Cargo dependency · [`crates/old-reports/Cargo.toml:8`](../../../crates/old-reports/Cargo.toml#L8)

## Neighbours

```mermaid
flowchart TB
  crate__old_reports("crate old-reports · library")
  crate__orders("crate orders · library"):::this
  crate__stock("crate stock · library")
  crate__old_reports --> crate__orders
  crate__orders --> crate__stock
  classDef this stroke-width:3px
```
