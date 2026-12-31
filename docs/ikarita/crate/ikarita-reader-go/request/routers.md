---
type: Part
title: "module ikarita-reader-go::request::routers"
description: "The routers of the Go code and their routes (33e, \"The routes\"): which router holds which other one, with the prefix, through functions, fields and variables."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-go`](../../ikarita-reader-go.md) › [module `ikarita-reader-go::request`](../request.md) › module `ikarita-reader-go::request::routers`

# module `ikarita-reader-go::request::routers`

- Kind: module
- Code: [`crates/reader-go/src/request/routers.rs`](../../../../../crates/reader-go/src/request/routers.rs)

## What it does

> The routers of the Go code and their routes (33e, "The routes"): which
> router holds which other one, with the prefix, through functions,
> fields and variables.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code, and 4 relations of parts inside · [`crates/reader-go/src/request/routers.rs:8`](../../../../../crates/reader-go/src/request/routers.rs#L8)
- [module `ikarita-reader-go::request::handlers`](handlers.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-go/src/request/routers.rs:10`](../../../../../crates/reader-go/src/request/routers.rs#L10)
- [module `ikarita-reader-go::request::index`](~69ndex.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`crates/reader-go/src/request/routers.rs:11`](../../../../../crates/reader-go/src/request/routers.rs#L11)
- [module `ikarita-reader-go::request::outline`](outline.md) · approximate · `use` line, path in the code, and 5 relations of parts inside · [`crates/reader-go/src/request/routers.rs:12`](../../../../../crates/reader-go/src/request/routers.rs#L12)
- [module `ikarita-reader-go::request::texts`](texts.md) · approximate · 3 relations of parts inside · [`crates/reader-go/src/request/routers/node.rs:6`](../../../../../crates/reader-go/src/request/routers/node.rs#L6)
- [module `ikarita-reader-go::request::values`](values.md) · approximate · `use` line, and 4 relations of parts inside · [`crates/reader-go/src/request/routers.rs:13`](../../../../../crates/reader-go/src/request/routers.rs#L13)
- [module `ikarita-reader-go::request::words`](words.md) · approximate · `use` line, path in the code, and 6 relations of parts inside · [`crates/reader-go/src/request/routers.rs:14`](../../../../../crates/reader-go/src/request/routers.rs#L14)

Indirect: 2 more parts, through the parts above.

## Used by

None.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 6 parts inside, 7 related parts outside and 28 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-go::request::routers::calls`](routers/calls.md) · The calls that add a route or a router to a router. · uses 6, used by 0
- [module `ikarita-reader-go::request::routers::mux`](routers/mux.md) · The routes of gorilla/mux: a chain of calls on one route. · uses 4, used by 0
- [module `ikarita-reader-go::request::routers::node`](routers/node.md) · The router that a step of a function is. · uses 6, used by 0
- [module `ikarita-reader-go::request::routers::own`](routers/own.md) · A router type that the App makes itself around the router of a library (33e, "The limits"): the reader sees its routes and does not read them. · uses 4, used by 0
- [module `ikarita-reader-go::request::routers::paths`](routers/paths.md) · The labels of the routes: each path with the prefixes of the routers around it. · uses 2, used by 0

### Row 2

- [module `ikarita-reader-go::request::routers::rows`](routers/rows.md) · The routes of a list: `for _, r := range routes { mux.Handle(r.path, r.handler) }` gives one route for each row of the list. · uses 6, used by 2
