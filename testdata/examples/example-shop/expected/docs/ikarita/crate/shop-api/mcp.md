---
type: Part
title: "module shop-api::mcp"
description: "The MCP server."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `shop-api`](../shop-api.md) › module `shop-api::mcp`

# module `shop-api::mcp`

- Kind: module
- Code: [`crates/shop-api/src/mcp.rs`](../../../../crates/shop-api/src/mcp.rs)

## What it does

> The MCP server.

## Entry points and pages

- MCP `tool find_product` · [`crates/shop-api/src/mcp.rs:31`](../../../../crates/shop-api/src/mcp.rs#L31)
- MCP `tool place_order` · [`crates/shop-api/src/mcp.rs:58`](../../../../crates/shop-api/src/mcp.rs#L58)

## Uses

- [crate `shop-core`](../shop-core.md) · approximate · `use` line · [`crates/shop-api/src/mcp.rs:3`](../../../../crates/shop-api/src/mcp.rs#L3)
- [module `shop-api::auth`](auth.md) · approximate · `use` line · [`crates/shop-api/src/mcp.rs:4`](../../../../crates/shop-api/src/mcp.rs#L4)
- [module `shop-api::error`](error.md) · approximate · `use` line · [`crates/shop-api/src/mcp.rs:5`](../../../../crates/shop-api/src/mcp.rs#L5)
- [module `shop-api::state`](state.md) · approximate · `use` line · [`crates/shop-api/src/mcp.rs:6`](../../../../crates/shop-api/src/mcp.rs#L6)

Indirect: 1 more part, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__shop_core("crate shop-core · library"):::outside
  crate__shop_api__auth["module auth"]
  crate__shop_api__error["module error"]
  crate__shop_api__mcp["module mcp"]:::this
  crate__shop_api__state["module state"]
  crate__shop_api__mcp -.-> crate__shop_core
  crate__shop_api__mcp -.-> crate__shop_api__auth
  crate__shop_api__mcp -.-> crate__shop_api__error
  crate__shop_api__mcp -.-> crate__shop_api__state
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
