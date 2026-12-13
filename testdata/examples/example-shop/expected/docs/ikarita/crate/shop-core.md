---
type: Part
title: "crate shop-core"
description: "The rules of the shop: what an order is, how a price is calculated, and when a product is in stock."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `shop-core`

# crate `shop-core`

- Kind: crate
- Output: library
- Code: [`crates/shop-core/src/lib.rs`](../../../crates/shop-core/src/lib.rs)

## What it does

> The rules of the shop: what an order is, how a price is calculated, and
> when a product is in stock. It has no knowledge of HTTP or of the database.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [crate `shop-admin`](shop-admin.md) · exact · Cargo dependency · [`crates/shop-admin/Cargo.toml:9`](../../../crates/shop-admin/Cargo.toml#L9)
- [crate `shop-api`](shop-api.md) · exact · Cargo dependency, and 4 relations of parts inside · [`crates/shop-api/Cargo.toml:12`](../../../crates/shop-api/Cargo.toml#L12)
- [crate `shop-cli`](shop-cli.md) · exact · Cargo dependency · [`crates/shop-cli/Cargo.toml:14`](../../../crates/shop-cli/Cargo.toml#L14)
- [crate `shop-notify`](shop-notify.md) · exact · Cargo dependency · [`crates/shop-notify/Cargo.toml:9`](../../../crates/shop-notify/Cargo.toml#L9)
- [crate `shop-store`](shop-store.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/shop-store/Cargo.toml:9`](../../../crates/shop-store/Cargo.toml#L9)

## Neighbours

```mermaid
flowchart TB
  crate__shop_admin("crate shop-admin · desktop app")
  crate__shop_api("crate shop-api · Worker")
  crate__shop_cli("crate shop-cli · binary")
  crate__shop_core("crate shop-core · library"):::this
  crate__shop_notify("crate shop-notify · library")
  crate__shop_store("crate shop-store · library")
  crate__shop_admin --> crate__shop_core
  crate__shop_api --> crate__shop_core
  crate__shop_cli --> crate__shop_core
  crate__shop_notify --> crate__shop_core
  crate__shop_store --> crate__shop_core
  classDef this stroke-width:3px
```

## Inside

This level has 5 parts inside, 0 related parts outside and 2 relations.

```mermaid
flowchart TB
  subgraph crate__shop_core ["crate shop-core · library"]
    crate__shop_core__money["module money"]
    crate__shop_core__order["module order"]
    crate__shop_core__pricing["module pricing"]
    crate__shop_core__product["module product"]
    crate__shop_core__stock["module stock"]
  end
  crate__shop_core__order -.-> crate__shop_core__pricing
  crate__shop_core__pricing -.-> crate__shop_core__order
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `shop-core::money`](shop-core/money.md) · No description in the code. · uses 0, used by 0
- [module `shop-core::order`](shop-core/order.md) · What an order is: the lines of products that a customer buys, and the state of the order. · uses 1, used by 1
- [module `shop-core::product`](shop-core/product.md) · What a product is: its name, its unit price and its picture. · uses 0, used by 0
- [module `shop-core::stock`](shop-core/stock.md) · When a product is in stock: the count of each product, and the rule for an order. · uses 0, used by 0

### Row 2

- [module `shop-core::pricing`](shop-core/pricing.md) · How a price is calculated: the price of each line of an order, with the discount for a large quantity. · uses 1, used by 1
