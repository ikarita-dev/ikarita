---
type: Part
title: "module shop-store::orders"
description: "Reads and writes the orders."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `shop-store`](../shop-store.md) › module `shop-store::orders`

# module `shop-store::orders`

- Kind: module
- Code: [`crates/shop-store/src/orders.rs`](../../../../crates/shop-store/src/orders.rs)

## What it does

> Reads and writes the orders.

## Entry points and pages

None.

## Uses

- [crate `shop-core`](../shop-core.md) · approximate · `use` line · [`crates/shop-store/src/orders.rs:3`](../../../../crates/shop-store/src/orders.rs#L3)
- [D1 database `shop-production`](../../data-store/d1-shop-production.md) · exact · binding `DB` · [`crates/shop-store/src/orders.rs:14`](../../../../crates/shop-store/src/orders.rs#L14)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__shop_core("crate shop-core · library"):::outside
  data_store__d1_shop_production[("D1 database shop-production")]:::outside
  crate__shop_store__orders["module orders"]:::this
  crate__shop_store__orders -.-> crate__shop_core
  crate__shop_store__orders --> data_store__d1_shop_production
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
