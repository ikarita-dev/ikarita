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
- content folders that the code names by a path that is not a fixed text
  - [`crates/api/src/plants.rs:13`](../../crates/api/src/plants.rs#L13)
- entry points of frameworks with no pattern
- folders that the code names by a path that fits two places of the repository
  - [`crates/api/src/plants.rs:17`](../../crates/api/src/plants.rs#L17)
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

0 of 3 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

## The top of the repository

The top of the repository has 5 parts and 4 relations.

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]
  data_store__content_folder_crates_T2fapi_T2fdata[("content folder crates/api/data")]
  data_store__content_folder_crates_T2fguide_T2ftips[("content folder crates/guide/tips")]
  crate__api("crate api · binary")
  crate__guide("crate guide · library")
  crate__api -.-> data_store__content_folder_content
  crate__api -.-> data_store__content_folder_crates_T2fapi_T2fdata
  crate__api --> crate__guide
  crate__guide -.-> data_store__content_folder_crates_T2fguide_T2ftips
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [crate `api`](crate/api.md) · binary · The server of the garden. · uses 3, used by 0

### Row 2

- [crate `guide`](crate/guide.md) · library · The guide of the gardener. · uses 1, used by 1

### Row 3

- [content folder `content`](data-store/content-folder-content.md) · Content folder: files `2 .md`. · uses 0, used by 1
- [content folder `crates/api/data`](data-store/content-folder-crates~2fapi~2fdata.md) · Content folder: files `1 .json`. · uses 0, used by 1
- [content folder `crates/guide/tips`](data-store/content-folder-crates~2fguide~2ftips.md) · Content folder: files `1 .md`. · uses 0, used by 1
