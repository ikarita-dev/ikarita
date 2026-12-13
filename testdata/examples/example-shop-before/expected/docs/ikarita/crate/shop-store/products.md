---
type: Part
title: "module shop-store::products"
description: "Reads and writes the products."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `shop-store`](../shop-store.md) › module `shop-store::products`

# module `shop-store::products`

- Kind: module
- Code: [`crates/shop-store/src/products.rs`](../../../../crates/shop-store/src/products.rs)

## What it does

> Reads and writes the products.

## Entry points and pages

None.

## Uses

- [D1 database `shop-production`](../../data-store/d1-shop-production.md) · exact · binding `DB` · [`crates/shop-store/src/products.rs:12`](../../../../crates/shop-store/src/products.rs#L12)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  data_store__d1_shop_production[("D1 database shop-production")]:::outside
  crate__shop_store__products["module products"]:::this
  crate__shop_store__products --> data_store__d1_shop_production
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
