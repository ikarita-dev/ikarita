---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.1.0-alpha.25"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## What the map did not look for

- Axum routes from .merge, .route_service, .nest_service and .fallback, and .nest prefixes across functions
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
- services that the code reaches by an address from configuration or a variable
- static and content folders of Go and Rust code
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- which Rust code a cfg condition or a feature turns off

## Descriptions

0 of 3 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

## The top of the repository

The top of the repository has 2 parts and 1 relation.

```mermaid
flowchart TB
  crate__api("crate api · binary")
  crate__guide("crate guide · library")
  crate__api --> crate__guide
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [crate `api`](crate/api.md) · binary · Answers the questions of the garden. · uses 1, used by 0

### Row 2

- [crate `guide`](crate/guide.md) · library · Holds the tips of the garden. · uses 0, used by 1
