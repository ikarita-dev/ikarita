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

- Rust code inside macro calls
- Rust relations through a re-export, a glob import or a method call
- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- binding names with no data store in a Wrangler file
  - [`workers/a/src/lib.rs:8`](../../workers/a/src/lib.rs#L8)
- calls over the network with no fixed address or path in the code
- calls through a trait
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
- worker::Router routes that are not in one chain from Router::new

## Descriptions

0 of 5 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

## The top of the repository

The top of the repository has 7 parts and 10 relations.

```mermaid
flowchart TB
  crate__lonely("crate lonely · library")
  crate__shared_a("crate shared-a · library")
  crate__shared_both("crate shared-both · library")
  crate__worker_a("crate worker-a · Worker")
  crate__worker_b("crate worker-b · Worker")
  data_store__d1_db_a[("D1 database db-a")]
  data_store__d1_db_b[("D1 database db-b")]
  crate__lonely --> data_store__d1_db_a
  crate__lonely --> data_store__d1_db_b
  crate__shared_a --> data_store__d1_db_a
  crate__shared_both --> data_store__d1_db_a
  crate__shared_both --> data_store__d1_db_b
  crate__worker_a --> crate__shared_a
  crate__worker_a --> crate__shared_both
  crate__worker_a --> data_store__d1_db_a
  crate__worker_b --> crate__shared_both
  crate__worker_b --> data_store__d1_db_b
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [crate `lonely`](crate/lonely.md) · library · The code that no Worker uses. · uses 2, used by 0
- [crate `worker-a`](crate/worker-a.md) · Worker · The Worker A. · uses 3, used by 0
- [crate `worker-b`](crate/worker-b.md) · Worker · The Worker B. · uses 2, used by 0

### Row 2

- [crate `shared-a`](crate/shared-a.md) · library · The code that only Worker A uses. · uses 1, used by 1
- [crate `shared-both`](crate/shared-both.md) · library · The code that both Workers use. · uses 2, used by 2

### Row 3

- [D1 database `db-a`](data-store/d1-db-a.md) · D1 database: binding `DB`, database name `db-a`. · uses 0, used by 4
- [D1 database `db-b`](data-store/d1-db-b.md) · D1 database: binding `DB`, database name `db-b`. · uses 0, used by 3
