---
type: Part
title: "module ikarita-reader-rust::request::follow"
description: "The way of a request through the functions (33d, \"How a call is followed\"): the index of the outlines, the names, the values of the steps and the routers."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::request`](../request.md) › module `ikarita-reader-rust::request::follow`

# module `ikarita-reader-rust::request::follow`

- Kind: module
- Code: [`crates/reader-rust/src/request/follow.rs`](../../../../../crates/reader-rust/src/request/follow.rs)

## What it does

> The way of a request through the functions (33d, "How a call is
> followed"): the index of the outlines, the names, the values of the
> steps and the routers. There is no compiler: only the written paths
> and types.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · 5 relations of parts inside · [`crates/reader-rust/src/request/follow/routers.rs:8`](../../../../../crates/reader-rust/src/request/follow/routers.rs#L8)
- [module `ikarita-reader-rust::code`](../code.md) · approximate · 1 relation of a part inside · [`crates/reader-rust/src/request/follow/index.rs:136`](../../../../../crates/reader-rust/src/request/follow/index.rs#L136)
- [module `ikarita-reader-rust::lookup`](../lookup.md) · approximate · 1 relation of a part inside · [`crates/reader-rust/src/request/follow/index.rs:9`](../../../../../crates/reader-rust/src/request/follow/index.rs#L9)
- [module `ikarita-reader-rust::module_ids`](../module_ids.md) · approximate · 2 relations of parts inside · [`crates/reader-rust/src/request/follow/index.rs:10`](../../../../../crates/reader-rust/src/request/follow/index.rs#L10)
- [module `ikarita-reader-rust::parts`](../parts.md) · approximate · 1 relation of a part inside · [`crates/reader-rust/src/request/follow/index.rs:11`](../../../../../crates/reader-rust/src/request/follow/index.rs#L11)
- [module `ikarita-reader-rust::request::outline`](outline.md) · approximate · 6 relations of parts inside · [`crates/reader-rust/src/request/follow/index.rs:13`](../../../../../crates/reader-rust/src/request/follow/index.rs#L13)
- [module `ikarita-reader-rust::request::sql`](sql.md) · approximate · 2 relations of parts inside · [`crates/reader-rust/src/request/follow/values.rs:14`](../../../../../crates/reader-rust/src/request/follow/values.rs#L14)
- [module `ikarita-reader-rust::request::words`](words.md) · approximate · 3 relations of parts inside · [`crates/reader-rust/src/request/follow/routers/answers.rs:8`](../../../../../crates/reader-rust/src/request/follow/routers/answers.rs#L8)

Indirect: 2 more parts, through the parts above.

## Used by

- [module `ikarita-reader-rust::request::functions`](functions.md) · approximate · `use` line · [`crates/reader-rust/src/request/functions.rs:7`](../../../../../crates/reader-rust/src/request/functions.rs#L7)
- [module `ikarita-reader-rust::request::reach`](reach.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/request/reach.rs:8`](../../../../../crates/reader-rust/src/request/reach.rs#L8)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 4 parts inside, 8 related parts outside and 18 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-rust::request::follow::routers`](follow/routers.md) · The routes of axum through the routers of all the functions (33d, "The routes"): a router is a small tree of routes, prefixes and other routers, and a root is a router that no other function uses. · uses 4, used by 0

### Row 2

- [module `ikarita-reader-rust::request::follow::values`](follow/values.md) · The value of each step of a function (33d, "How a call is followed"), and what the function reaches with it: other functions, tables and templates. · uses 6, used by 1

### Row 3

- [module `ikarita-reader-rust::request::follow::index`](follow/~69ndex.md) · The index of the outlines of the followed crates (33d): the modules with their functions, types, constants and imports, and the methods of each type and of each trait. · uses 6, used by 2
- [module `ikarita-reader-rust::request::follow::names`](follow/names.md) · What a path of the code names (33d, "How a call is followed"): a module, a type, a function or a constant, through the `use` items, the re-exports, the glob imports and the libraries of the repository. · uses 2, used by 2
