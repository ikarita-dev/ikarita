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

- REST `GET /orders/{id}` · [module `shop-api::routes::orders`](routes/orders.md) · [`crates/shop-api/src/routes/orders.rs:52`](../../../../crates/shop-api/src/routes/orders.rs#L52)
- REST `GET /products` · [module `shop-api::routes::products`](routes/products.md) · [`crates/shop-api/src/routes/products.rs:18`](../../../../crates/shop-api/src/routes/products.rs#L18)
- REST `POST /orders` · [module `shop-api::routes::orders`](routes/orders.md) · [`crates/shop-api/src/routes/orders.rs:24`](../../../../crates/shop-api/src/routes/orders.rs#L24)
- REST `POST /orders/{id}/refund` · [module `shop-api::routes::refunds`](routes/refunds.md) · [`crates/shop-api/src/routes/refunds.rs:12`](../../../../crates/shop-api/src/routes/refunds.rs#L12)

## Uses

- [crate `shop-core`](../shop-core.md) · approximate · 3 relations of parts inside · [`crates/shop-api/src/routes/orders.rs:3`](../../../../crates/shop-api/src/routes/orders.rs#L3)
- [crate `shop-notify`](../shop-notify.md) · approximate · 2 relations of parts inside · [`crates/shop-api/src/routes/orders.rs:5`](../../../../crates/shop-api/src/routes/orders.rs#L5)
- [module `shop-api::auth`](auth.md) · approximate · 1 relation of a part inside · [`crates/shop-api/src/routes/refunds.rs:6`](../../../../crates/shop-api/src/routes/refunds.rs#L6)
- [module `shop-api::error`](error.md) · approximate · 1 relation of a part inside · [`crates/shop-api/src/routes/refunds.rs:7`](../../../../crates/shop-api/src/routes/refunds.rs#L7)
- [module `shop-api::state`](state.md) · approximate · 1 relation of a part inside · [`crates/shop-api/src/routes/refunds.rs:8`](../../../../crates/shop-api/src/routes/refunds.rs#L8)
- [R2 bucket `shop-files`](../../data-store/r2-shop-files.md) · exact · 1 relation of a part inside · [`crates/shop-api/src/routes/products.rs:25`](../../../../crates/shop-api/src/routes/products.rs#L25)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Addresses to check

- `/orders`, `/orders/{id}`, `/orders/{id}/refund`, `/products`

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 3 parts inside, 6 related parts outside and 11 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `shop-api::routes::refunds`](routes/refunds.md) · The route to refund an order, for the staff of the shop. · uses 6, used by 0

### Row 2

- [module `shop-api::routes::orders`](routes/orders.md) · The routes to place an order and to read an order. · uses 3, used by 1
- [module `shop-api::routes::products`](routes/products.md) · The routes of the product list, with the pictures of the bucket. · uses 2, used by 1
