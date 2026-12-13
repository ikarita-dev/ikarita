---
type: Part
title: "module shop-api::routes::products"
description: "The routes of the product list, with the pictures of the bucket."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `shop-api`](../../shop-api.md) › [module `shop-api::routes`](../routes.md) › module `shop-api::routes::products`

# module `shop-api::routes::products`

- Kind: module
- Code: [`crates/shop-api/src/routes/products.rs`](../../../../../crates/shop-api/src/routes/products.rs)

## What it does

> The routes of the product list, with the pictures of the bucket.

## Entry points and pages

- REST `GET /products` · [`crates/shop-api/src/routes/products.rs:18`](../../../../../crates/shop-api/src/routes/products.rs#L18)

## Uses

- [crate `shop-core`](../../shop-core.md) · approximate · `use` line · [`crates/shop-api/src/routes/products.rs:3`](../../../../../crates/shop-api/src/routes/products.rs#L3)
- [R2 bucket `shop-files`](../../../data-store/r2-shop-files.md) · exact · binding `FILES` · [`crates/shop-api/src/routes/products.rs:25`](../../../../../crates/shop-api/src/routes/products.rs#L25)

## Used by

- [module `shop-api::routes::orders`](orders.md) · approximate · `use` line · [`crates/shop-api/src/routes/orders.rs:4`](../../../../../crates/shop-api/src/routes/orders.rs#L4)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__shop_core("crate shop-core · library"):::outside
  crate__shop_api__routes__orders["module orders"]
  crate__shop_api__routes__products["module products"]:::this
  data_store__r2_shop_files[("R2 bucket shop-files")]:::outside
  crate__shop_api__routes__orders -.-> crate__shop_api__routes__products
  crate__shop_api__routes__products -.-> crate__shop_core
  crate__shop_api__routes__products --> data_store__r2_shop_files
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
