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
- Worker routes and custom domains
  - [`wrangler.toml:3`](../../wrangler.toml#L3)
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- calls through a trait
- clap commands made with the builder API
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

0 of 4 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

## The top of the repository

The top of the repository has 4 parts and 2 relations.

```mermaid
flowchart TB
  crate__agent_card("crate agent-card · library")
  crate__api("crate api · Worker")
  crate__cli("crate cli · binary")
  crate__status("crate status · binary")
  crate__api --> crate__agent_card
  crate__cli -.-> crate__api
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [crate `cli`](crate/cli.md) · binary · The command line of the shop. · uses 1, used by 0
- [crate `status`](crate/status.md) · binary · Reads the news of the shop. · uses 0, used by 0

### Row 2

- [crate `agent-card`](crate/agent-card.md) · library · The agent card of the shop. · uses 0, used by 1
- [crate `api`](crate/api.md) · Worker · The API of the shop, on a Worker. · uses 1, used by 1
