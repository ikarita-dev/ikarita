---
type: Part
title: "module shop-core::pricing"
description: "How a price is calculated: the price of each line of an order, with the discount for a large quantity."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `shop-core`](../shop-core.md) › module `shop-core::pricing`

# module `shop-core::pricing`

- Kind: module
- Code: [`crates/shop-core/src/pricing.rs`](../../../../crates/shop-core/src/pricing.rs)

## What it does

> How a price is calculated: the price of each line of an order, with the discount for a large quantity.

## Entry points and pages

None.

## Uses

- [module `shop-core::order`](order.md) · approximate · `use` line · [`crates/shop-core/src/pricing.rs:3`](../../../../crates/shop-core/src/pricing.rs#L3)

## Used by

- [module `shop-core::order`](order.md) · approximate · `use` line · [`crates/shop-core/src/order.rs:3`](../../../../crates/shop-core/src/order.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__shop_core__order["module order"]
  crate__shop_core__pricing["module pricing"]:::this
  crate__shop_core__order -.-> crate__shop_core__pricing
  crate__shop_core__pricing -.-> crate__shop_core__order
  classDef this stroke-width:3px
```
