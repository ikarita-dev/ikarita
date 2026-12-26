---
type: Spec
title: "ikarita v0 spec — the committed map: examples"
description: "Gives two files of the committed map of example-shop byte for byte, the README and the page of the crate shop-api, written exactly by the rules of the committed map; the tests are in 09e."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-27T02:45:36+09:00" }
---

This file is the fourth of five files on the committed map. It gives two
files of the committed map of `example-shop` (see
[The example repository example-shop](/spec/03f-example-shop.md)), byte for
byte, as the rules of [The committed map](/spec/09a-committed-map.md),
[The pictures](/spec/09b-committed-map-pictures.md) and
[The pages](/spec/09c-committed-map-pages.md) give them. They are the
reference for a builder.
[The tests](/spec/09e-committed-map-tests.md) gives two more pages and the
tests.

Each example is in a block of `~~~` here; the block is not in the file.
The version in the README is `0.0.0`: the example tests give this version
to the core (see [the tests](/spec/09e-committed-map-tests.md)).

# The README

`docs/ikarita/README.md`. Level 1 has 9 parts and 12 relations; its
picture is below the limit (9 boxes, 12 lines, at most 4 boxes in one
rank). The ranks: `shop-admin`, `shop-api`, `shop-cli` and `tools/sync`
are rank 2, `shop-notify` and `shop-store` rank 1, `shop-core` rank 0. The
ranks 0 and 1 share one row.

~~~markdown
---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## Addresses to check

A page with the section "Addresses to check" names the addresses that can use its file: check them after a change of it. This list can miss an address. The map does not follow a layer, a job, a function that a template calls or a trait of a library.

## What the map did not look for

- Axum routes from .route_service and .nest_service
- Go code that build constraints exclude for linux/amd64
- Go imports that a replace directive sends to a different module
- Rust code inside macro calls
- Rust relations through a re-export, a glob import or a method call
- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- calls through a trait
- checks that a layer does before an Axum handler
- clap commands made with the builder API
- cobra command trees across Go packages
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- static folders of Go code in a library other than net/http, Gin, Echo and Fiber
- static folders of Rust code in a library other than tower-http, Actix, Rocket, Warp, rust-embed and include_dir
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux
- whether a Tauri command is registered
- which Rust code a cfg condition or a feature turns off
- worker::Router routes that are not in one chain from Router::new

## Descriptions

5 of 30 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [crate `shop-notify`](crate/shop-notify.md) · [`crates/shop-notify/src/lib.rs`](../../crates/shop-notify/src/lib.rs)
- [Go package `tools/sync/internal/shopapi`](go-module/tools-sync/internal-shopapi.md) · [`tools/sync/internal/shopapi/client.go`](../../tools/sync/internal/shopapi/client.go)
- [module `shop-api::state`](crate/shop-api/state.md) · [`crates/shop-api/src/state.rs`](../../crates/shop-api/src/state.rs)
- [module `shop-core::money`](crate/shop-core/money.md) · [`crates/shop-core/src/money.rs`](../../crates/shop-core/src/money.rs)
- [module `shop-store::migrate`](crate/shop-store/migrate.md) · [`crates/shop-store/src/migrate.rs`](../../crates/shop-store/src/migrate.rs)

## The top of the repository

The top of the repository has 9 parts and 12 relations.

```mermaid
flowchart TB
  crate__shop_admin("crate shop-admin · desktop app")
  crate__shop_api("crate shop-api · Worker")
  crate__shop_cli("crate shop-cli · binary")
  crate__shop_core("crate shop-core · library")
  crate__shop_notify("crate shop-notify · library")
  crate__shop_store("crate shop-store · library")
  data_store__d1_shop_production[("D1 database shop-production")]
  go_module__tools_sync{{"Go module tools/sync"}}
  data_store__r2_shop_files[("R2 bucket shop-files")]
  crate__shop_admin --> crate__shop_core
  crate__shop_admin --> crate__shop_store
  crate__shop_api --> crate__shop_core
  crate__shop_api --> crate__shop_notify
  crate__shop_api --> crate__shop_store
  crate__shop_api --> data_store__r2_shop_files
  crate__shop_cli --> crate__shop_core
  crate__shop_cli --> crate__shop_store
  crate__shop_notify --> crate__shop_core
  crate__shop_store --> crate__shop_core
  crate__shop_store --> data_store__d1_shop_production
  crate__shop_store --> data_store__r2_shop_files
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [crate `shop-admin`](crate/shop-admin.md) · desktop app · The desktop app for the staff of the shop. · uses 2, used by 0
- [crate `shop-api`](crate/shop-api.md) · Worker · The public API of the shop. · uses 4, used by 0
- [crate `shop-cli`](crate/shop-cli.md) · binary · The command-line tool of the shop. · uses 2, used by 0
- [Go module `tools/sync`](go-module/tools-sync.md) · Package sync copies the product list of the supplier into the shop each night. · uses 0, used by 0

### Row 2

- [crate `shop-core`](crate/shop-core.md) · library · The rules of the shop: what an order is, how a price is calculated, and when a product is in stock. · uses 0, used by 5
- [crate `shop-notify`](crate/shop-notify.md) · library · No description yet. · uses 1, used by 1
- [crate `shop-store`](crate/shop-store.md) · library · Reads and writes orders, products and files. · uses 3, used by 3

### Row 3

- [D1 database `shop-production`](data-store/d1-shop-production.md) · D1 database: binding `DB`, database name `shop-production`. · uses 0, used by 1
- [R2 bucket `shop-files`](data-store/r2-shop-files.md) · R2 bucket: binding `FILES`, bucket name `shop-files`. · uses 0, used by 2
~~~

# A crate with parts inside: crate/shop-api.md

The doc comment at the top of `crates/shop-api/src/lib.rs` (lines 1–7):
"The public API of the shop. It answers each request from the web shop /
and from agents, checks who the caller is, and gives the work to /
`shop-core`. / (empty) / # Bindings / (empty) / The Worker reads the
bucket `FILES`." The `#[event(fetch)]` handler is on line 31, and line 40
names the binding `FILES`. The Cargo dependencies are on lines 12, 13 and
14 of `crates/shop-api/Cargo.toml`.

~~~markdown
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

None.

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

This part has 5 parts inside, 4 related parts outside and 13 relations.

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
- [module `shop-api::state`](shop-api/state.md) · No description yet. · uses 1, used by 3
~~~

Notes: the line `routes` → `r2:shop-files` is solid, because the binding
of `routes::products` behind it is exact. The ranks of the inside are
`mcp` and `routes` 2, `auth` 1, `error` and `state` 0; the ranks 0 and 1
share row 2. Indirect: `shop-store` uses `d1:shop-production`.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D100, D114 | The README (the picture below the limit) |
| D110, D113 | A crate with parts inside |

# Related

- [The committed map](/spec/09a-committed-map.md)
- [The committed map: pictures](/spec/09b-committed-map-pictures.md)
- [The committed map: pages](/spec/09c-committed-map-pages.md)
- [The committed map: more examples and the tests](/spec/09e-committed-map-tests.md)
- [The example repository example-shop](/spec/03f-example-shop.md)
- [The small examples](/spec/03d-small-examples.md)
