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

## Descriptions

0 of 17 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

## The top of the repository

The top of the repository has 5 parts and 4 relations.

```mermaid
flowchart TB
  crate__uses_app("crate uses-app · library, binary")
  crate__uses_core("crate uses-core · library")
  crate__uses_old("crate uses-old · library")
  crate__uses_store("crate uses-store · library")
  crate__uses_Uutil("crate uses_util · library")
  crate__uses_app --> crate__uses_core
  crate__uses_app --> crate__uses_store
  crate__uses_app --> crate__uses_Uutil
  crate__uses_old --> crate__uses_core
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [crate `uses-app`](crate/uses-app.md) · library, binary · The app of the example. · uses 3, used by 0
- [crate `uses-old`](crate/uses-old.md) · library · An old crate of the edition 2015. · uses 1, used by 0

### Row 2

- [crate `uses-core`](crate/uses-core.md) · library · The rules of the example: money and orders. · uses 0, used by 2
- [crate `uses-store`](crate/uses-store.md) · library · The store, which the app names with a rename. · uses 0, used by 1
- [crate `uses_util`](crate/uses_util.md) · library · Small helpers, in a package whose name has `_`. · uses 0, used by 1
