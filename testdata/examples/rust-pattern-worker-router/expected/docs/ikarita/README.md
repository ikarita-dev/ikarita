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
- worker::Router routes that are not a string literal
  - [`src/lib.rs:22`](../../src/lib.rs#L22)
- worker::Router routes that are not in one chain from Router::new

## Descriptions

1 of 6 parts has no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [folder `web/src`](js-app/web/src.md) · [`web/src/app.ts`](../../web/src/app.ts)

## The top of the repository

The top of the repository has 2 parts and 2 relations.

```mermaid
flowchart TB
  crate__items_worker("crate items-worker · Worker")
  js_app__web("Vite website web")
  crate__items_worker --> js_app__web
  js_app__web -.-> crate__items_worker
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [crate `items-worker`](crate/items-worker.md) · Worker · The Worker that keeps the items. · uses 1, used by 1

### Row 2

- [Vite website `web`](js-app/web.md) · The website of the items. · uses 1, used by 1
