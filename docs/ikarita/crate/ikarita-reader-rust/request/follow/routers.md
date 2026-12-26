---
type: Part
title: "module ikarita-reader-rust::request::follow::routers"
description: "The routes of axum through the routers of all the functions (33d, \"The routes\"): a router is a small tree of routes, prefixes and other routers, and a root is a router that no other function uses."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-rust`](../../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::request`](../../request.md) › [module `ikarita-reader-rust::request::follow`](../follow.md) › module `ikarita-reader-rust::request::follow::routers`

# module `ikarita-reader-rust::request::follow::routers`

- Kind: module
- Code: [`crates/reader-rust/src/request/follow/routers.rs`](../../../../../../crates/reader-rust/src/request/follow/routers.rs)

## What it does

> The routes of axum through the routers of all the functions (33d, "The
> routes"): a router is a small tree of routes, prefixes and other
> routers, and a root is a router that no other function uses.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-rust/src/request/follow/routers.rs:8`](../../../../../../crates/reader-rust/src/request/follow/routers.rs#L8)
- [module `ikarita-reader-rust::request::follow::values`](values.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`crates/reader-rust/src/request/follow/routers.rs:10`](../../../../../../crates/reader-rust/src/request/follow/routers.rs#L10)
- [module `ikarita-reader-rust::request::outline`](../outline.md) · approximate · `use` line, path in the code, and 4 relations of parts inside · [`crates/reader-rust/src/request/follow/routers.rs:11`](../../../../../../crates/reader-rust/src/request/follow/routers.rs#L11)
- [module `ikarita-reader-rust::request::words`](../words.md) · approximate · 2 relations of parts inside · [`crates/reader-rust/src/request/follow/routers/answers.rs:8`](../../../../../../crates/reader-rust/src/request/follow/routers/answers.rs#L8)

Indirect: 6 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__request__follow__routers["module routers"]:::this
  crate__ikarita_reader_rust__request__follow__values["module values"]
  crate__ikarita_reader_rust__request__outline["module outline"]:::outside
  crate__ikarita_reader_rust__request__words["module words"]:::outside
  crate__ikarita_reader_rust__request__follow__routers -.-> crate__ikarita_model
  crate__ikarita_reader_rust__request__follow__routers -.-> crate__ikarita_reader_rust__request__follow__values
  crate__ikarita_reader_rust__request__follow__routers -.-> crate__ikarita_reader_rust__request__outline
  crate__ikarita_reader_rust__request__follow__routers -.-> crate__ikarita_reader_rust__request__words
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 4 parts inside, 4 related parts outside and 11 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__request__follow__values["module values"]:::outside
  crate__ikarita_reader_rust__request__outline["module outline"]:::outside
  crate__ikarita_reader_rust__request__words["module words"]:::outside
  subgraph crate__ikarita_reader_rust__request__follow__routers ["module routers"]
    crate__ikarita_reader_rust__request__follow__routers__answers["module answers"]
    crate__ikarita_reader_rust__request__follow__routers__calls["module calls"]
    crate__ikarita_reader_rust__request__follow__routers__list["module list"]
    crate__ikarita_reader_rust__request__follow__routers__tree["module tree"]
  end
  crate__ikarita_reader_rust__request__follow__routers__answers -.-> crate__ikarita_reader_rust__request__follow__values
  crate__ikarita_reader_rust__request__follow__routers__answers -.-> crate__ikarita_reader_rust__request__outline
  crate__ikarita_reader_rust__request__follow__routers__answers -.-> crate__ikarita_reader_rust__request__words
  crate__ikarita_reader_rust__request__follow__routers__calls -.-> crate__ikarita_reader_rust__request__follow__routers__tree
  crate__ikarita_reader_rust__request__follow__routers__calls -.-> crate__ikarita_reader_rust__request__follow__values
  crate__ikarita_reader_rust__request__follow__routers__calls -.-> crate__ikarita_reader_rust__request__outline
  crate__ikarita_reader_rust__request__follow__routers__calls -.-> crate__ikarita_reader_rust__request__words
  crate__ikarita_reader_rust__request__follow__routers__list -.-> crate__ikarita_model
  crate__ikarita_reader_rust__request__follow__routers__list -.-> crate__ikarita_reader_rust__request__follow__routers__tree
  crate__ikarita_reader_rust__request__follow__routers__list -.-> crate__ikarita_reader_rust__request__outline
  crate__ikarita_reader_rust__request__follow__routers__tree -.-> crate__ikarita_reader_rust__request__outline
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-rust::request::follow::routers::answers`](routers/answers.md) · The handler of each method of a route: `get(list).post(books::add)`, `on(MethodFilter::GET, list)`, a closure, or a function that gives the method router. · uses 3, used by 0
- [module `ikarita-reader-rust::request::follow::routers::calls`](routers/calls.md) · The router that a call gives: the one of a function, or the one of a method of a trait, whose type the call around it says. · uses 4, used by 0
- [module `ikarita-reader-rust::request::follow::routers::list`](routers/list.md) · The routes of a router with their complete paths: each route passes the prefixes of the routers around it. · uses 3, used by 0

### Row 2

- [module `ikarita-reader-rust::request::follow::routers::tree`](routers/tree.md) · The router of a step as a small tree: routes, prefixes and the routers of other functions, with what each call gives them. · uses 1, used by 2
