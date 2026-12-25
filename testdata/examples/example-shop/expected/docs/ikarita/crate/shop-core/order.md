---
type: Part
title: "module shop-core::order"
description: "What an order is: the lines of products that a customer buys, and the state of the order."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `shop-core`](../shop-core.md) › module `shop-core::order`

# module `shop-core::order`

- Kind: module
- Code: [`crates/shop-core/src/order.rs`](../../../../crates/shop-core/src/order.rs)

## What it does

> What an order is: the lines of products that a customer buys, and the state of the order.

## Entry points and pages

None.

## Uses

- [module `shop-core::pricing`](pricing.md) · approximate · `use` line · [`crates/shop-core/src/order.rs:3`](../../../../crates/shop-core/src/order.rs#L3)

## Used by

- [module `shop-core::pricing`](pricing.md) · approximate · `use` line · [`crates/shop-core/src/pricing.rs:3`](../../../../crates/shop-core/src/pricing.rs#L3)

## Addresses to check

- `/orders`, `/orders/{id}`, `/orders/{id}/refund`, `/products`

## Neighbours

```mermaid
flowchart TB
  crate__shop_core__order["module order"]:::this
  crate__shop_core__pricing["module pricing"]
  crate__shop_core__order -.-> crate__shop_core__pricing
  crate__shop_core__pricing -.-> crate__shop_core__order
  classDef this stroke-width:3px
```
