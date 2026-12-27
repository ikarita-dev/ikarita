---
type: Part
title: "module ikarita-core::request::router"
description: "The route of each line of the picture of a request (33b, \"The lines\"): on the grid, from the side of one box to the side of another, never through a box, a head or a row."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::request`](../request.md) › module `ikarita-core::request::router`

# module `ikarita-core::request::router`

- Kind: module
- Code: [`crates/core/src/request/router.rs`](../../../../../crates/core/src/request/router.rs)

## What it does

> The route of each line of the picture of a request (33b, "The lines"):
> on the grid, from the side of one box to the side of another, never
> through a box, a head or a row. Whole numbers only, and one order of the
> steps with the same cost: the same picture gives the same routes.

## Entry points and pages

None.

## Uses

- [module `ikarita-core::request::shapes`](shapes.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/core/src/request/router.rs:11`](../../../../../crates/core/src/request/router.rs#L11)

## Used by

- [module `ikarita-core::request::arrivals`](arrivals.md) · approximate · `use` line · [`crates/core/src/request/arrivals.rs:9`](../../../../../crates/core/src/request/arrivals.rs#L9)
- [module `ikarita-core::request::drawing`](drawing.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/core/src/request/drawing.rs:11`](../../../../../crates/core/src/request/drawing.rs#L11)

Indirect: 18 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__request__arrivals["module arrivals"]
  crate__ikarita_core__request__drawing["module drawing"]
  crate__ikarita_core__request__router["module router"]:::this
  crate__ikarita_core__request__shapes["module shapes"]
  crate__ikarita_core__request__arrivals -.-> crate__ikarita_core__request__router
  crate__ikarita_core__request__drawing -.-> crate__ikarita_core__request__router
  crate__ikarita_core__request__router -.-> crate__ikarita_core__request__shapes
  classDef this stroke-width:3px
```

## Inside

This part has 3 parts inside, 1 related part outside and 4 relations.

```mermaid
flowchart TB
  crate__ikarita_core__request__shapes["module shapes"]:::outside
  subgraph crate__ikarita_core__request__router ["module router"]
    crate__ikarita_core__request__router__far["module far"]
    crate__ikarita_core__request__router__find["module find"]
    crate__ikarita_core__request__router__search["module search"]
  end
  crate__ikarita_core__request__router__far -.-> crate__ikarita_core__request__shapes
  crate__ikarita_core__request__router__find -.-> crate__ikarita_core__request__router__far
  crate__ikarita_core__request__router__find -.-> crate__ikarita_core__request__router__search
  crate__ikarita_core__request__router__find -.-> crate__ikarita_core__request__shapes
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-core::request::router::find`](router/find.md) · Finds the route of one line between two boxes, and accepts a good route early for a quiet line. · uses 3, used by 0

### Row 2

- [module `ikarita-core::request::router::far`](router/far.md) · Tells the search of a line the least cost that is still left, so that it looks at fewer places. · uses 1, used by 1
- [module `ikarita-core::request::router::search`](router/search.md) · Holds the memory and the queue of the route search, used again for each line of a picture. · uses 0, used by 1
