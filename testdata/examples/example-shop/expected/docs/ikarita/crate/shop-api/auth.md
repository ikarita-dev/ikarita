---
type: Part
title: "module shop-api::auth"
description: "Checks the token of a caller and says if the caller is a customer, a staff member or an agent."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `shop-api`](../shop-api.md) › module `shop-api::auth`

# module `shop-api::auth`

- Kind: module
- Code: [`crates/shop-api/src/auth.rs`](../../../../crates/shop-api/src/auth.rs)

## What it does

> Checks the token of a caller and says if the caller is a customer, a staff member or an agent.

## Entry points and pages

None.

## Uses

- [module `shop-api::error`](error.md) · approximate · `use` line · [`crates/shop-api/src/auth.rs:3`](../../../../crates/shop-api/src/auth.rs#L3)
- [module `shop-api::state`](state.md) · approximate · `use` line · [`crates/shop-api/src/auth.rs:4`](../../../../crates/shop-api/src/auth.rs#L4)

Indirect: 1 more part, through the parts above.

## Used by

- [module `shop-api::mcp`](mcp.md) · approximate · `use` line · [`crates/shop-api/src/mcp.rs:4`](../../../../crates/shop-api/src/mcp.rs#L4)
- [module `shop-api::routes`](routes.md) · approximate · 1 relation of a part inside · [`crates/shop-api/src/routes/refunds.rs:6`](../../../../crates/shop-api/src/routes/refunds.rs#L6)

## Addresses to check

- `/orders/{id}/refund`

## Neighbours

```mermaid
flowchart TB
  crate__shop_api__auth["module auth"]:::this
  crate__shop_api__error["module error"]
  crate__shop_api__mcp["module mcp"]
  crate__shop_api__routes["module routes"]
  crate__shop_api__state["module state"]
  crate__shop_api__auth -.-> crate__shop_api__error
  crate__shop_api__auth -.-> crate__shop_api__state
  crate__shop_api__mcp -.-> crate__shop_api__auth
  crate__shop_api__routes -.-> crate__shop_api__auth
  classDef this stroke-width:3px
```
