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
- binding names with no data store in a Wrangler file
  - [`crates/data/src/cache.rs:16`](../../crates/data/src/cache.rs#L16)
- calls over the network with no fixed address or path in the code
- calls through a trait
- checks that a layer does before an Axum handler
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
- which Rust code a cfg condition or a feature turns off
- worker::Router routes that are not in one chain from Router::new

## Descriptions

2 of 13 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Go module `tools`](go-module/tools.md) · [`tools/go.mod`](../../tools/go.mod)
- [Go module `tools/a/b`](go-module/tools-a-b.md) · [`tools/a/b/go.mod`](../../tools/a/b/go.mod)

## The top of the repository

The top of the repository has 6 parts and 2 relations.

```mermaid
flowchart TB
  crate__app("crate app · Worker")
  crate__data("crate data · library")
  crate__notes("crate notes · library")
  data_store__d1_app_db[("D1 database app-db")]
  go_module__tools{{"Go module tools"}}
  go_module__tools_a_b{{"Go module tools/a/b"}}
  crate__app --> crate__data
  crate__app --> data_store__d1_app_db
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [crate `app`](crate/app.md) · Worker · The Worker of the app. · uses 2, used by 0
- [crate `notes`](crate/notes.md) · library · The notes that the staff writes about a row. · uses 0, used by 0
- [Go module `tools`](go-module/tools.md) · No description yet. · uses 0, used by 0
- [Go module `tools/a/b`](go-module/tools-a-b.md) · No description yet. · uses 0, used by 0

### Row 2

- [crate `data`](crate/data.md) · library · The data of the app: the cache of the sessions and the store of the rows. · uses 0, used by 1

### Row 3

- [D1 database `app-db`](data-store/d1-app-db.md) · D1 database: binding `DB`, database name `app-db`. · uses 0, used by 1
