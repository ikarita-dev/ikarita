---
type: Part
title: "crate shop-api"
description: "The public API of the shop."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `shop-api`

# crate `shop-api`

- Kind: crate
- Output: Worker
- Code: [`crates/shop-api/src/lib.rs`](../../../crates/shop-api/src/lib.rs)
- Tags: `axum`, `rmcp`, `worker`

## What it does

> The public API of the shop. It answers each request from the web shop
> and from agents, checks who the caller is, and gives the work to
> `shop-core`.
>
> ### Bindings
>
> The Worker reads the bucket `FILES`.

## Entry points and pages

- REST `GET /orders/{id}` · [module `shop-api::routes::orders`](shop-api/routes/orders.md) · [`crates/shop-api/src/routes/orders.rs:52`](../../../crates/shop-api/src/routes/orders.rs#L52)
- REST `GET /products` · [module `shop-api::routes::products`](shop-api/routes/products.md) · [`crates/shop-api/src/routes/products.rs:18`](../../../crates/shop-api/src/routes/products.rs#L18)
- REST `POST /orders` · [module `shop-api::routes::orders`](shop-api/routes/orders.md) · [`crates/shop-api/src/routes/orders.rs:24`](../../../crates/shop-api/src/routes/orders.rs#L24)
- REST `POST /orders/{id}/refund` · [module `shop-api::routes::refunds`](shop-api/routes/refunds.md) · [`crates/shop-api/src/routes/refunds.rs:12`](../../../crates/shop-api/src/routes/refunds.rs#L12)
- MCP `tool find_product` · [module `shop-api::mcp`](shop-api/mcp.md) · [`crates/shop-api/src/mcp.rs:31`](../../../crates/shop-api/src/mcp.rs#L31)
- MCP `tool place_order` · [module `shop-api::mcp`](shop-api/mcp.md) · [`crates/shop-api/src/mcp.rs:58`](../../../crates/shop-api/src/mcp.rs#L58)
- Worker `fetch` · [`crates/shop-api/src/lib.rs:31`](../../../crates/shop-api/src/lib.rs#L31)

## Uses

- [crate `shop-core`](shop-core.md) · exact · Cargo dependency, and 4 relations of parts inside · [`crates/shop-api/Cargo.toml:12`](../../../crates/shop-api/Cargo.toml#L12)
- [crate `shop-notify`](shop-notify.md) · exact · Cargo dependency, and 2 relations of parts inside · [`crates/shop-api/Cargo.toml:13`](../../../crates/shop-api/Cargo.toml#L13)
- [crate `shop-store`](shop-store.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/shop-api/Cargo.toml:14`](../../../crates/shop-api/Cargo.toml#L14)
- [R2 bucket `shop-files`](../data-store/r2-shop-files.md) · exact · binding `FILES`, and 1 relation of a part inside · [`crates/shop-api/src/lib.rs:40`](../../../crates/shop-api/src/lib.rs#L40)

Indirect: 1 more part, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__shop_api("crate shop-api · Worker"):::this
  crate__shop_core("crate shop-core · library")
  crate__shop_notify("crate shop-notify · library")
  crate__shop_store("crate shop-store · library")
  data_store__r2_shop_files[("R2 bucket shop-files")]
  crate__shop_api --> crate__shop_core
  crate__shop_api --> crate__shop_notify
  crate__shop_api --> crate__shop_store
  crate__shop_api --> data_store__r2_shop_files
  classDef this stroke-width:3px
```

## Inside

This level has 5 parts inside, 4 related parts outside and 13 relations.

```mermaid
flowchart TB
  crate__shop_core("crate shop-core · library"):::outside
  crate__shop_notify("crate shop-notify · library"):::outside
  crate__shop_store("crate shop-store · library"):::outside
  data_store__r2_shop_files[("R2 bucket shop-files")]:::outside
  subgraph crate__shop_api ["crate shop-api · Worker"]
    crate__shop_api__auth["module auth"]
    crate__shop_api__error["module error"]
    crate__shop_api__mcp["module mcp"]
    crate__shop_api__routes["module routes"]
    crate__shop_api__state["module state"]
  end
  crate__shop_api__auth -.-> crate__shop_api__error
  crate__shop_api__auth -.-> crate__shop_api__state
  crate__shop_api__mcp -.-> crate__shop_core
  crate__shop_api__mcp -.-> crate__shop_api__auth
  crate__shop_api__mcp -.-> crate__shop_api__error
  crate__shop_api__mcp -.-> crate__shop_api__state
  crate__shop_api__routes -.-> crate__shop_core
  crate__shop_api__routes -.-> crate__shop_notify
  crate__shop_api__routes -.-> crate__shop_api__auth
  crate__shop_api__routes -.-> crate__shop_api__error
  crate__shop_api__routes -.-> crate__shop_api__state
  crate__shop_api__routes --> data_store__r2_shop_files
  crate__shop_api__state -.-> crate__shop_store
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `shop-api::mcp`](shop-api/mcp.md) · The MCP server. · uses 4, used by 0
- [module `shop-api::routes`](shop-api/routes.md) · The HTTP routes. · uses 6, used by 0

### Row 2

- [module `shop-api::auth`](shop-api/auth.md) · Checks the token of a caller and says if the caller is a customer, a staff member or an agent. · uses 2, used by 2
- [module `shop-api::error`](shop-api/error.md) · The one error type of the API, and how each error becomes an HTTP answer. · uses 0, used by 3
- [module `shop-api::state`](shop-api/state.md) · No description in the code. · uses 1, used by 3
