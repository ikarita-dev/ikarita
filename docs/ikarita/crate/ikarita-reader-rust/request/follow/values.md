---
type: Part
title: "module ikarita-reader-rust::request::follow::values"
description: "The value of each step of a function (33d, \"How a call is followed\"), and what the function reaches with it: other functions, tables and templates."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-rust`](../../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::request`](../../request.md) › [module `ikarita-reader-rust::request::follow`](../follow.md) › module `ikarita-reader-rust::request::follow::values`

# module `ikarita-reader-rust::request::follow::values`

- Kind: module
- Code: [`crates/reader-rust/src/request/follow/values.rs`](../../../../../../crates/reader-rust/src/request/follow/values.rs)

## What it does

> The value of each step of a function (33d, "How a call is followed"),
> and what the function reaches with it: other functions, tables and
> templates.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, and 7 relations of parts inside · [`crates/reader-rust/src/request/follow/values.rs:9`](../../../../../../crates/reader-rust/src/request/follow/values.rs#L9)
- [module `ikarita-reader-rust::request::follow::index`](~69ndex.md) · approximate · `use` line · [`crates/reader-rust/src/request/follow/values.rs:11`](../../../../../../crates/reader-rust/src/request/follow/values.rs#L11)
- [module `ikarita-reader-rust::request::follow::names`](names.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`crates/reader-rust/src/request/follow/values.rs:12`](../../../../../../crates/reader-rust/src/request/follow/values.rs#L12)
- [module `ikarita-reader-rust::request::outline`](../outline.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`crates/reader-rust/src/request/follow/values.rs:13`](../../../../../../crates/reader-rust/src/request/follow/values.rs#L13)
- [module `ikarita-reader-rust::request::words`](../words.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-rust/src/request/follow/values.rs:14`](../../../../../../crates/reader-rust/src/request/follow/values.rs#L14)

Indirect: 4 more parts, through the parts above.

## Used by

- [module `ikarita-reader-rust::request::follow::routers`](routers.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`crates/reader-rust/src/request/follow/routers.rs:10`](../../../../../../crates/reader-rust/src/request/follow/routers.rs#L10)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__request__follow___T69ndex["module index"]
  crate__ikarita_reader_rust__request__follow__names["module names"]
  crate__ikarita_reader_rust__request__follow__routers["module routers"]
  crate__ikarita_reader_rust__request__follow__values["module values"]:::this
  crate__ikarita_reader_rust__request__outline["module outline"]:::outside
  crate__ikarita_reader_rust__request__words["module words"]:::outside
  crate__ikarita_reader_rust__request__follow__routers -.-> crate__ikarita_reader_rust__request__follow__values
  crate__ikarita_reader_rust__request__follow__values -.-> crate__ikarita_model
  crate__ikarita_reader_rust__request__follow__values -.-> crate__ikarita_reader_rust__request__follow___T69ndex
  crate__ikarita_reader_rust__request__follow__values -.-> crate__ikarita_reader_rust__request__follow__names
  crate__ikarita_reader_rust__request__follow__values -.-> crate__ikarita_reader_rust__request__outline
  crate__ikarita_reader_rust__request__follow__values -.-> crate__ikarita_reader_rust__request__words
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 4 related parts outside and 12 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__request__follow__names["module names"]:::outside
  crate__ikarita_reader_rust__request__outline["module outline"]:::outside
  crate__ikarita_reader_rust__request__words["module words"]:::outside
  subgraph crate__ikarita_reader_rust__request__follow__values ["module values"]
    crate__ikarita_reader_rust__request__follow__values__constants["module constants"]
    crate__ikarita_reader_rust__request__follow__values__queries["module queries"]
    crate__ikarita_reader_rust__request__follow__values__run["module run"]
  end
  crate__ikarita_reader_rust__request__follow__values__constants -.-> crate__ikarita_reader_rust__request__follow__names
  crate__ikarita_reader_rust__request__follow__values__constants -.-> crate__ikarita_reader_rust__request__follow__values__run
  crate__ikarita_reader_rust__request__follow__values__constants -.-> crate__ikarita_reader_rust__request__outline
  crate__ikarita_reader_rust__request__follow__values__queries -.-> crate__ikarita_model
  crate__ikarita_reader_rust__request__follow__values__queries -.-> crate__ikarita_reader_rust__request__follow__names
  crate__ikarita_reader_rust__request__follow__values__queries -.-> crate__ikarita_reader_rust__request__follow__values__run
  crate__ikarita_reader_rust__request__follow__values__queries -.-> crate__ikarita_reader_rust__request__outline
  crate__ikarita_reader_rust__request__follow__values__queries -.-> crate__ikarita_reader_rust__request__words
  crate__ikarita_reader_rust__request__follow__values__run -.-> crate__ikarita_model
  crate__ikarita_reader_rust__request__follow__values__run -.-> crate__ikarita_reader_rust__request__follow__names
  crate__ikarita_reader_rust__request__follow__values__run -.-> crate__ikarita_reader_rust__request__outline
  crate__ikarita_reader_rust__request__follow__values__run -.-> crate__ikarita_reader_rust__request__words
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-rust::request::follow::values::constants`](values/constants.md) · The constants that a path names: one, or with a trait the one of each type that implements it (`Self::Dialect::ALL`). · uses 3, used by 0
- [module `ikarita-reader-rust::request::follow::values::queries`](values/queries.md) · The queries whose text the code of a function does not say (35a): a person must know that the tables of an address can miss one. · uses 5, used by 0

### Row 2

- [module `ikarita-reader-rust::request::follow::values::run`](values/run.md) · The steps of one function, one after the other: each one has a value, and it can reach a function, a table or a template. · uses 4, used by 2
