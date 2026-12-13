---
type: Part
title: "module shop-api::routes::orders"
description: "The routes to place an order and to read an order."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `shop-api`](../../shop-api.md) › [module `shop-api::routes`](../routes.md) › module `shop-api::routes::orders`

# module `shop-api::routes::orders`

- Kind: module
- Code: [`crates/shop-api/src/routes/orders.rs`](../../../../../crates/shop-api/src/routes/orders.rs)

## What it does

> The routes to place an order and to read an order.

## Entry points and pages

- REST `GET /orders/{id}` · [`crates/shop-api/src/routes/orders.rs:52`](../../../../../crates/shop-api/src/routes/orders.rs#L52)
- REST `POST /orders` · [`crates/shop-api/src/routes/orders.rs:24`](../../../../../crates/shop-api/src/routes/orders.rs#L24)

## Uses

- [crate `shop-core`](../../shop-core.md) · approximate · `use` line · [`crates/shop-api/src/routes/orders.rs:3`](../../../../../crates/shop-api/src/routes/orders.rs#L3)
- [crate `shop-notify`](../../shop-notify.md) · approximate · `use` line · [`crates/shop-api/src/routes/orders.rs:5`](../../../../../crates/shop-api/src/routes/orders.rs#L5)
- [module `shop-api::routes::products`](products.md) · approximate · `use` line · [`crates/shop-api/src/routes/orders.rs:4`](../../../../../crates/shop-api/src/routes/orders.rs#L4)

Indirect: 1 more part, through the parts above.

## Used by

- [module `shop-api::routes::refunds`](refunds.md) · approximate · `use` line · [`crates/shop-api/src/routes/refunds.rs:3`](../../../../../crates/shop-api/src/routes/refunds.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__shop_core("crate shop-core · library"):::outside
  crate__shop_notify("crate shop-notify · library"):::outside
  crate__shop_api__routes__orders["module orders"]:::this
  crate__shop_api__routes__products["module products"]
  crate__shop_api__routes__refunds["module refunds"]
  crate__shop_api__routes__orders -.-> crate__shop_core
  crate__shop_api__routes__orders -.-> crate__shop_notify
  crate__shop_api__routes__orders -.-> crate__shop_api__routes__products
  crate__shop_api__routes__refunds -.-> crate__shop_api__routes__orders
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
