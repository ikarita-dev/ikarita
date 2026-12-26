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

The top of the repository has 8 parts and 4 relations.

```mermaid
flowchart TB
  crate__admin_worker("crate admin-worker · Worker")
  crate__app_worker("crate app-worker · Worker")
  crate__b("crate b · Worker")
  crate__lib("crate lib · library")
  data_store__d1_admin[("D1 database admin")]
  data_store__d1_app[("D1 database app")]
  data_store__d1_b_db[("D1 database b-db")]
  data_store__d1_loose[("D1 database loose")]
  crate__admin_worker --> data_store__d1_admin
  crate__app_worker --> data_store__d1_app
  crate__b --> crate__lib
  crate__lib --> data_store__d1_b_db
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [crate `admin-worker`](crate/admin-worker.md) · Worker · The Worker of the administrators, deployed from deploy/admin. · uses 1, used by 0
- [crate `app-worker`](crate/app-worker.md) · Worker · The Worker of the app. · uses 1, used by 0
- [crate `b`](crate/b.md) · Worker · The Worker b, made from the classic template. · uses 1, used by 0

### Row 2

- [crate `lib`](crate/lib.md) · library · The code that only the Worker b uses. · uses 1, used by 1

### Row 3

- [D1 database `admin`](data-store/d1-admin.md) · D1 database: binding `DB`, database name `admin`. · uses 0, used by 1
- [D1 database `app`](data-store/d1-app.md) · D1 database: binding `DB`, database name `app`. · uses 0, used by 1
- [D1 database `b-db`](data-store/d1-b-db.md) · D1 database: binding `DB`, database name `b-db`. · uses 0, used by 1
- [D1 database `loose`](data-store/d1-loose.md) · D1 database: binding `DB`, database name `loose`. · uses 0, used by 0
