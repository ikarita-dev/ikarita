---
type: Part
title: "module shop-api::error"
description: "The one error type of the API, and how each error becomes an HTTP answer."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `shop-api`](../shop-api.md) › module `shop-api::error`

# module `shop-api::error`

- Kind: module
- Code: [`crates/shop-api/src/error.rs`](../../../../crates/shop-api/src/error.rs)

## What it does

> The one error type of the API, and how each error becomes an HTTP answer.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `shop-api::auth`](auth.md) · approximate · `use` line · [`crates/shop-api/src/auth.rs:3`](../../../../crates/shop-api/src/auth.rs#L3)
- [module `shop-api::mcp`](mcp.md) · approximate · `use` line · [`crates/shop-api/src/mcp.rs:5`](../../../../crates/shop-api/src/mcp.rs#L5)
- [module `shop-api::routes`](routes.md) · approximate · 1 relation of a part inside · [`crates/shop-api/src/routes/refunds.rs:7`](../../../../crates/shop-api/src/routes/refunds.rs#L7)

## Neighbours

```mermaid
flowchart TB
  crate__shop_api__auth["module auth"]
  crate__shop_api__error["module error"]:::this
  crate__shop_api__mcp["module mcp"]
  crate__shop_api__routes["module routes"]
  crate__shop_api__auth -.-> crate__shop_api__error
  crate__shop_api__mcp -.-> crate__shop_api__error
  crate__shop_api__routes -.-> crate__shop_api__error
  classDef this stroke-width:3px
```
