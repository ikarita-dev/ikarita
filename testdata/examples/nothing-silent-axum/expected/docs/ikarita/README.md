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
- Rust code inside macro calls
- Rust files outside a Cargo package
  - [`jobs/nightly.rs`](../../jobs/nightly.rs)
- Rust relations through a re-export, a glob import or a method call
- SQL with a table name that is not a fixed text
  - [`api/src/stats.rs:17`](../../api/src/stats.rs#L17)
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- calls through a trait
- checks that a layer does before an Axum handler
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- static folders of Rust code in a library other than tower-http, Actix, Rocket, Warp, rust-embed and include_dir
- tables that only a job or a command uses
- tests, examples, benchmarks and build scripts
- the table gardeners, which no CREATE TABLE of the repository makes
  - [`api/src/visits.rs:7`](../../api/src/visits.rs#L7)
- the table visits, which no CREATE TABLE of the repository makes
  - [`api/src/visits.rs:7`](../../api/src/visits.rs#L7)
- which Rust code a cfg condition or a feature turns off

## Descriptions

3 of 4 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [module `garden-api::sheds`](crate/garden-api/sheds.md) · [`api/src/sheds.rs`](../../api/src/sheds.rs)
- [module `garden-api::stats`](crate/garden-api/stats.md) · [`api/src/stats.rs`](../../api/src/stats.rs)
- [module `garden-api::visits`](crate/garden-api/visits.md) · [`api/src/visits.rs`](../../api/src/visits.rs)

## The top of the repository

The top of the repository has 2 parts and 1 relation.

```mermaid
flowchart TB
  crate__garden_api("crate garden-api · binary")
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  crate__garden_api --> data_store__database_postgresql
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [crate `garden-api`](crate/garden-api.md) · binary · The beds of a shared garden. · uses 1, used by 0

### Row 2

- [PostgreSQL database `PostgreSQL`](data-store/database-postgresql.md) · PostgreSQL database. · uses 0, used by 1
