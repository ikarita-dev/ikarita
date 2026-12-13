---
type: Part
title: "module api::routes"
description: "The routes of the API."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `api`](../api.md) › module `api::routes`

# module `api::routes`

- Kind: module
- Code: [`crates/api/src/routes/mod.rs`](../../../../crates/api/src/routes/mod.rs)

## What it does

> The routes of the API.

## Entry points and pages

- REST `DELETE /users` · [module `api::routes::admin`](routes/admin.md) · [`crates/api/src/routes/admin.rs:15`](../../../../crates/api/src/routes/admin.rs#L15)
- REST `DELETE /users/:id` · [module `api::routes::admin`](routes/admin.md) · [`crates/api/src/routes/admin.rs:16`](../../../../crates/api/src/routes/admin.rs#L16)
- REST `GET /orders/{id}` · [`crates/api/src/routes/mod.rs:10`](../../../../crates/api/src/routes/mod.rs#L10)
- REST `GET /products` · [`crates/api/src/routes/mod.rs:9`](../../../../crates/api/src/routes/mod.rs#L9)
- REST `GET /users` · [module `api::routes::admin`](routes/admin.md) · [`crates/api/src/routes/admin.rs:15`](../../../../crates/api/src/routes/admin.rs#L15)
- REST `PATCH /users/:id` · [module `api::routes::admin`](routes/admin.md) · [`crates/api/src/routes/admin.rs:16`](../../../../crates/api/src/routes/admin.rs#L16)
- REST `POST /products` · [`crates/api/src/routes/mod.rs:9`](../../../../crates/api/src/routes/mod.rs#L9)

## Uses

None at this level.

## Used by

None at this level.

## Neighbours

None at this level.

## Inside

This level has 3 parts inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__api__routes ["module routes"]
    crate__api__routes__admin["module admin"]
    crate__api__routes__orders["module orders"]
    crate__api__routes__products["module products"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `api::routes::admin`](routes/admin.md) · The routes of the staff of the shop. · uses 0, used by 0
- [module `api::routes::orders`](routes/orders.md) · The handlers of the orders. · uses 0, used by 0
- [module `api::routes::products`](routes/products.md) · The handlers of the product list. · uses 0, used by 0
