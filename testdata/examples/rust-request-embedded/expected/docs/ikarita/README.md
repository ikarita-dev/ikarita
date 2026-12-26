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
- Rust relations through a re-export, a glob import or a method call
- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- calls through a trait
- checks that a layer does before an Axum handler
- entry points of frameworks with no pattern
- folders that the code serves and that hold code of the map
  - [`src/assets.rs:13`](../../src/assets.rs#L13)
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

4 of 8 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Node.js program `notice-board-assets`](js-app/@root.md) · [`package.json`](../../package.json)
- [JavaScript file `assets/source/app.js`](js-app/@root/assets/source/app~2ejs.md) · [`assets/source/app.js`](../../assets/source/app.js)
- [folder `assets`](js-app/@root/assets.md) · [`assets/source/app.js`](../../assets/source/app.js)
- [folder `assets/source`](js-app/@root/assets/source.md) · [`assets/source/app.js`](../../assets/source/app.js)

## The top of the repository

The top of the repository has 4 parts and 2 relations.

```mermaid
flowchart TB
  crate__notice_board("crate notice-board · binary")
  data_store__database_sqlite[("SQLite database SQLite")]
  js_app___Aroot("Node.js program notice-board-assets")
  outside_service__service_smtp[/"e-mail server SMTP"/]
  crate__notice_board --> data_store__database_sqlite
  crate__notice_board --> outside_service__service_smtp
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores and the outside services are in the last rows.

### Row 1

- [crate `notice-board`](crate/notice-board.md) · binary · A board of notices that answers in one program with its files. · uses 2, used by 0
- [Node.js program `notice-board-assets`](js-app/@root.md) · No description yet. · uses 0, used by 0

### Row 2

- [SQLite database `SQLite`](data-store/database-sqlite.md) · SQLite database. · uses 0, used by 1

### Row 3

- [e-mail server `SMTP`](outside-service/service-smtp.md) · E-mail server. · uses 0, used by 1
