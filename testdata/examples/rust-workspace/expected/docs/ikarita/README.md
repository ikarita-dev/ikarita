---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## What the map did not look for

- Cargo packages under a workspace that does not include them
  - [`tools/shop-orphan/Cargo.toml`](../../tools/shop-orphan/Cargo.toml)
- Rust code inside macro calls
- Rust relations through a re-export, a glob import or a method call
- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- calls through a trait
- database packages that do not name their engine
  - [`crates/shop-api/Cargo.toml:11`](../../crates/shop-api/Cargo.toml#L11)
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- static folders of Rust code in a library other than tower-http, Actix, Rocket, Warp, rust-embed and include_dir
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux
- which Rust code a cfg condition or a feature turns off

## Descriptions

0 of 5 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

## The top of the repository

The top of the repository has 6 parts and 4 relations.

```mermaid
flowchart TB
  crate__shop_api("crate shop-api · library")
  crate__shop_core("crate shop-core · library")
  crate__shop_legacy("crate shop-legacy · library")
  crate__shop_store("crate shop-store · library")
  crate__shop_util("crate shop-util · library")
  data_store__database_sqlite[("SQLite database SQLite")]
  crate__shop_api --> crate__shop_core
  crate__shop_api --> crate__shop_store
  crate__shop_api --> crate__shop_util
  crate__shop_api --> data_store__database_sqlite
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [crate `shop-api`](crate/shop-api.md) · library · The public API of the shop. · uses 4, used by 0
- [crate `shop-legacy`](crate/shop-legacy.md) · library · The old import of the shop, outside the workspace. · uses 0, used by 0

### Row 2

- [crate `shop-core`](crate/shop-core.md) · library · The core types of the shop. · uses 0, used by 1
- [crate `shop-store`](crate/shop-store.md) · library · Keeps the orders of the shop. · uses 0, used by 1
- [crate `shop-util`](crate/shop-util.md) · library · Small helpers that the API needs. · uses 0, used by 1

### Row 3

- [SQLite database `SQLite`](data-store/database-sqlite.md) · SQLite database. · uses 0, used by 1
