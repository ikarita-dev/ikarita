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

3 of 16 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [crate `shop-silent`](crate/shop-silent.md) · [`crates/shop-silent/src/lib.rs`](../../crates/shop-silent/src/lib.rs)
- [module `shop-text::included`](crate/shop-text/included.md) · [`crates/shop-text/src/included.rs`](../../crates/shop-text/src/included.rs)
- [module `shop-text::missing`](crate/shop-text/missing.md) · [`crates/shop-text/src/missing.rs`](../../crates/shop-text/src/missing.rs)

## The top of the repository

The top of the repository has 4 parts and 0 relations.

```mermaid
flowchart TB
  crate__shop_docs("crate shop-docs · library")
  crate__shop_inherit("crate shop-inherit · library")
  crate__shop_silent("crate shop-silent · library")
  crate__shop_text("crate shop-text · library")
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [crate `shop-docs`](crate/shop-docs.md) · library · Writes the documents of the shop. Each document has one owner. · uses 0, used by 0
- [crate `shop-inherit`](crate/shop-inherit.md) · library · The words of the whole shop. · uses 0, used by 0
- [crate `shop-silent`](crate/shop-silent.md) · library · No description yet. · uses 0, used by 0
- [crate `shop-text`](crate/shop-text.md) · library · Formats the texts of the shop. · uses 0, used by 0
