---
type: Part
title: "module shop-store::migrate"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `shop-store`](../shop-store.md) › module `shop-store::migrate`

# module `shop-store::migrate`

- Kind: module
- Code: [`crates/shop-store/src/migrate.rs`](../../../../crates/shop-store/src/migrate.rs)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [D1 database `shop-production`](../../data-store/d1-shop-production.md) · exact · binding `DB` · [`crates/shop-store/src/migrate.rs:8`](../../../../crates/shop-store/src/migrate.rs#L8)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  data_store__d1_shop_production[("D1 database shop-production")]:::outside
  crate__shop_store__migrate["module migrate"]:::this
  crate__shop_store__migrate --> data_store__d1_shop_production
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
