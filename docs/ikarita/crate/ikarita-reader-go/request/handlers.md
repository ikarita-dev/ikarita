---
type: Part
title: "module ikarita-reader-go::request::handlers"
description: "The function that answers a route (33e, \"The routes\"): through the functions around it, a function that makes it, and a type with `ServeHTTP`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-go`](../../ikarita-reader-go.md) › [module `ikarita-reader-go::request`](../request.md) › module `ikarita-reader-go::request::handlers`

# module `ikarita-reader-go::request::handlers`

- Kind: module
- Code: [`crates/reader-go/src/request/handlers.rs`](../../../../../crates/reader-go/src/request/handlers.rs)

## What it does

> The function that answers a route (33e, "The routes"): through the
> functions around it, a function that makes it, and a type with
> `ServeHTTP`.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-go::request::index`](~69ndex.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/handlers.rs:5`](../../../../../crates/reader-go/src/request/handlers.rs#L5)
- [module `ikarita-reader-go::request::outline`](outline.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/handlers.rs:6`](../../../../../crates/reader-go/src/request/handlers.rs#L6)
- [module `ikarita-reader-go::request::values`](values.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/handlers.rs:7`](../../../../../crates/reader-go/src/request/handlers.rs#L7)

Indirect: 4 more parts, through the parts above.

## Used by

- [module `ikarita-reader-go::request::reach`](reach.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-go/src/request/reach.rs:11`](../../../../../crates/reader-go/src/request/reach.rs#L11)
- [module `ikarita-reader-go::request::routers`](routers.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-go/src/request/routers.rs:10`](../../../../../crates/reader-go/src/request/routers.rs#L10)
- [module `ikarita-reader-go::request::values`](values.md) · approximate · `use` line · [`crates/reader-go/src/request/values.rs:8`](../../../../../crates/reader-go/src/request/values.rs#L8)

Indirect: 5 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go__request__handlers["module handlers"]:::this
  crate__ikarita_reader_go__request___T69ndex["module index"]
  crate__ikarita_reader_go__request__outline["module outline"]
  crate__ikarita_reader_go__request__reach["module reach"]
  crate__ikarita_reader_go__request__routers["module routers"]
  crate__ikarita_reader_go__request__values["module values"]
  crate__ikarita_reader_go__request__handlers -.-> crate__ikarita_reader_go__request___T69ndex
  crate__ikarita_reader_go__request__handlers -.-> crate__ikarita_reader_go__request__outline
  crate__ikarita_reader_go__request__handlers -.-> crate__ikarita_reader_go__request__values
  crate__ikarita_reader_go__request__reach -.-> crate__ikarita_reader_go__request__handlers
  crate__ikarita_reader_go__request__routers -.-> crate__ikarita_reader_go__request__handlers
  crate__ikarita_reader_go__request__values -.-> crate__ikarita_reader_go__request__handlers
  classDef this stroke-width:3px
```
