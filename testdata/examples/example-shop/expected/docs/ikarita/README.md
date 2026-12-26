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
