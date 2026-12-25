---
type: Part
title: "module shop-api::routes"
description: "The HTTP routes."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `shop-api`](../shop-api.md) › module `shop-api::routes`

# module `shop-api::routes`

- Kind: module
- Code: [`crates/shop-api/src/routes/mod.rs`](../../../../crates/shop-api/src/routes/mod.rs)

## What it does

> The HTTP routes.

## Entry points and pages

- REST `GET /orders/{id}` · [module `shop-api::routes::orders`](routes/orders.md) · [`crates/shop-api/src/routes/orders.rs:49`](../../../../crates/shop-api/src/routes/orders.rs#L49)
- REST `GET /products` · [module `shop-api::routes::products`](routes/products.md) · [`crates/shop-api/src/routes/products.rs:18`](../../../../crates/shop-api/src/routes/products.rs#L18)
- REST `POST /orders` · [module `shop-api::routes::orders`](routes/orders.md) · [`crates/shop-api/src/routes/orders.rs:23`](../../../../crates/shop-api/src/routes/orders.rs#L23)

## Uses

- [crate `shop-core`](../shop-core.md) · approximate · 2 relations of parts inside · [`crates/shop-api/src/routes/orders.rs:3`](../../../../crates/shop-api/src/routes/orders.rs#L3)
- [R2 bucket `shop-files`](../../data-store/r2-shop-files.md) · exact · 1 relation of a part inside · [`crates/shop-api/src/routes/products.rs:25`](../../../../crates/shop-api/src/routes/products.rs#L25)

## Used by

None.

## Addresses to check

- `/orders`, `/orders/{id}`, `/products`

## Neighbours

```mermaid
flowchart TB
  crate__shop_core("crate shop-core · library"):::outside
  crate__shop_api__routes["module routes"]:::this
  data_store__r2_shop_files[("R2 bucket shop-files")]:::outside
  crate__shop_api__routes -.-> crate__shop_core
  crate__shop_api__routes --> data_store__r2_shop_files
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 2 related parts outside and 4 relations.

```mermaid
flowchart TB
  crate__shop_core("crate shop-core · library"):::outside
  data_store__r2_shop_files[("R2 bucket shop-files")]:::outside
  subgraph crate__shop_api__routes ["module routes"]
    crate__shop_api__routes__orders["module orders"]
    crate__shop_api__routes__products["module products"]
  end
  crate__shop_api__routes__orders -.-> crate__shop_core
  crate__shop_api__routes__orders -.-> crate__shop_api__routes__products
  crate__shop_api__routes__products -.-> crate__shop_core
  crate__shop_api__routes__products --> data_store__r2_shop_files
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `shop-api::routes::orders`](routes/orders.md) · The routes to place an order and to read an order. · uses 2, used by 0

### Row 2

- [module `shop-api::routes::products`](routes/products.md) · The routes of the product list, with the pictures of the bucket. · uses 2, used by 1
