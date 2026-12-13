---
type: Part
title: "crate shop-admin"
description: "The desktop app for the staff of the shop."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `shop-admin`

# crate `shop-admin`

- Kind: crate
- Output: desktop app
- Code: [`crates/shop-admin/src/lib.rs`](../../../crates/shop-admin/src/lib.rs)
- Tags: `askama`, `tauri`

## What it does

> The desktop app for the staff of the shop.
>
> The window shows the orders and the stock, and lets the staff change
> the price of a product.

## Entry points and pages

- Desktop `command list_orders` · [`crates/shop-admin/src/main.rs:4`](../../../crates/shop-admin/src/main.rs#L4)
- Desktop `command set_price` · [`crates/shop-admin/src/main.rs:10`](../../../crates/shop-admin/src/main.rs#L10)
- Page `pages/orders.html` · [`crates/shop-admin/src/lib.rs:10`](../../../crates/shop-admin/src/lib.rs#L10)
- Page `pages/stock.html` · [`crates/shop-admin/src/lib.rs:17`](../../../crates/shop-admin/src/lib.rs#L17)

## Uses

- [crate `shop-core`](shop-core.md) · exact · Cargo dependency · [`crates/shop-admin/Cargo.toml:9`](../../../crates/shop-admin/Cargo.toml#L9)
- [crate `shop-store`](shop-store.md) · exact · Cargo dependency · [`crates/shop-admin/Cargo.toml:10`](../../../crates/shop-admin/Cargo.toml#L10)

Indirect: 2 more parts, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__shop_admin("crate shop-admin · desktop app"):::this
  crate__shop_core("crate shop-core · library")
  crate__shop_store("crate shop-store · library")
  crate__shop_admin --> crate__shop_core
  crate__shop_admin --> crate__shop_store
  classDef this stroke-width:3px
```
