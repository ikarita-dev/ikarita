---
type: Part
title: "crate api"
description: "The HTTP API of the shop."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `api`

# crate `api`

- Kind: crate
- Output: library
- Code: [`crates/api/src/lib.rs`](../../../crates/api/src/lib.rs)
- Tags: `axum`

## What it does

> The HTTP API of the shop.

## Entry points and pages

- REST `DELETE /admin/users` · [module `api::routes::admin`](api/routes/admin.md) · [`crates/api/src/routes/admin.rs:15`](../../../crates/api/src/routes/admin.rs#L15)
- REST `DELETE /admin/users/:id` · [module `api::routes::admin`](api/routes/admin.md) · [`crates/api/src/routes/admin.rs:16`](../../../crates/api/src/routes/admin.rs#L16)
- REST `GET /admin/health` · [module `api::routes::admin`](api/routes/admin.md) · [`crates/api/src/routes/admin.rs:17`](../../../crates/api/src/routes/admin.rs#L17)
- REST `GET /admin/users` · [module `api::routes::admin`](api/routes/admin.md) · [`crates/api/src/routes/admin.rs:15`](../../../crates/api/src/routes/admin.rs#L15)
- REST `GET /orders/{id}` · [module `api::routes::orders`](api/routes/orders.md) · [`crates/api/src/routes/mod.rs:10`](../../../crates/api/src/routes/mod.rs#L10)
- REST `GET /products` · [module `api::routes::products`](api/routes/products.md) · [`crates/api/src/routes/mod.rs:9`](../../../crates/api/src/routes/mod.rs#L9)
- REST `PATCH /admin/users/:id` · [module `api::routes::admin`](api/routes/admin.md) · [`crates/api/src/routes/admin.rs:16`](../../../crates/api/src/routes/admin.rs#L16)
- REST `POST /products` · [module `api::routes::products`](api/routes/products.md) · [`crates/api/src/routes/mod.rs:9`](../../../crates/api/src/routes/mod.rs#L9)

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__api ["crate api · library"]
    crate__api__routes["module routes"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `api::routes`](api/routes.md) · The routes of the API. · uses 0, used by 0
