---
type: Part
title: "module shop-api::state"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `shop-api`](../shop-api.md) › module `shop-api::state`

# module `shop-api::state`

- Kind: module
- Code: [`crates/shop-api/src/state.rs`](../../../../crates/shop-api/src/state.rs)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [crate `shop-store`](../shop-store.md) · approximate · `use` line · [`crates/shop-api/src/state.rs:1`](../../../../crates/shop-api/src/state.rs#L1)

## Used by

- [module `shop-api::auth`](auth.md) · approximate · `use` line · [`crates/shop-api/src/auth.rs:4`](../../../../crates/shop-api/src/auth.rs#L4)
- [module `shop-api::mcp`](mcp.md) · approximate · `use` line · [`crates/shop-api/src/mcp.rs:6`](../../../../crates/shop-api/src/mcp.rs#L6)
- [module `shop-api::routes`](routes.md) · approximate · 1 relation of a part inside · [`crates/shop-api/src/routes/refunds.rs:8`](../../../../crates/shop-api/src/routes/refunds.rs#L8)

## Neighbours

```mermaid
flowchart TB
  crate__shop_store("crate shop-store · library"):::outside
  crate__shop_api__auth["module auth"]
  crate__shop_api__mcp["module mcp"]
  crate__shop_api__routes["module routes"]
  crate__shop_api__state["module state"]:::this
  crate__shop_api__auth -.-> crate__shop_api__state
  crate__shop_api__mcp -.-> crate__shop_api__state
  crate__shop_api__routes -.-> crate__shop_api__state
  crate__shop_api__state -.-> crate__shop_store
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
