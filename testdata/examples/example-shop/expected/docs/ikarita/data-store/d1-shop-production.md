---
type: Part
title: "D1 database shop-production"
description: "D1 database: binding `DB`, database name `shop-production`."
x-ikarita-format: "1"
---

[Map](../README.md) › D1 database `shop-production`

# D1 database `shop-production`

- Kind: D1 database
- Code: [`crates/shop-api/wrangler.toml:9`](../../../crates/shop-api/wrangler.toml#L9)

## Used for

`shop-store ›`

- [module `shop-store::migrate`](../crate/shop-store/migrate.md): No description in the code. Binding `DB`.
- [module `shop-store::orders`](../crate/shop-store/orders.md): Reads and writes the orders. Binding `DB`.
- [module `shop-store::products`](../crate/shop-store/products.md): Reads and writes the products. Binding `DB`.

## What it does

- Binding: `DB`
- Database name: `shop-production`
- Environment: `staging: shop-staging`
- Worker: `shop-api`
- Wrangler file: [`crates/shop-api/wrangler.toml`](../../../crates/shop-api/wrangler.toml)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [crate `shop-store`](../crate/shop-store.md) · exact · 3 relations of parts inside · [`crates/shop-store/src/migrate.rs:8`](../../../crates/shop-store/src/migrate.rs#L8)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__shop_store("crate shop-store · library")
  data_store__d1_shop_production[("D1 database shop-production")]:::this
  crate__shop_store --> data_store__d1_shop_production
  classDef this stroke-width:3px
```
