---
type: Part
title: "module ikarita-reader-rust::request::outline"
description: "The outline of one Rust file for the path of a request (33d, \"Which code the reader follows\"): its functions with their calls, the fields of its types, its constants with a text and its SQL texts."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::request`](../request.md) › module `ikarita-reader-rust::request::outline`

# module `ikarita-reader-rust::request::outline`

- Kind: module
- Code: [`crates/reader-rust/src/request/outline.rs`](../../../../../crates/reader-rust/src/request/outline.rs)

## What it does

> The outline of one Rust file for the path of a request (33d, "Which
> code the reader follows"): its functions with their calls, the fields
> of its types, its constants with a text and its SQL texts. The parse
> child makes it from the syntax tree, so the reader keeps no tree. Its
> JSON has short keys and no empty field: the reader reads one outline
> for each file.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · 2 relations of parts inside · [`crates/reader-rust/src/request/outline/macros.rs:11`](../../../../../crates/reader-rust/src/request/outline/macros.rs#L11)
- [module `ikarita-reader-rust::patterns`](../patterns.md) · approximate · 5 relations of parts inside · [`crates/reader-rust/src/request/outline/body.rs:14`](../../../../../crates/reader-rust/src/request/outline/body.rs#L14)
- [module `ikarita-reader-rust::request::words`](words.md) · approximate · 3 relations of parts inside · [`crates/reader-rust/src/request/outline/body.rs:15`](../../../../../crates/reader-rust/src/request/outline/body.rs#L15)
- [module `ikarita-reader-rust::source`](../source.md) · approximate · 7 relations of parts inside · [`crates/reader-rust/src/request/outline/around.rs:8`](../../../../../crates/reader-rust/src/request/outline/around.rs#L8)

## Used by

- [module `ikarita-reader-rust::child`](../child.md) · approximate · `use` line · [`crates/reader-rust/src/child.rs:18`](../../../../../crates/reader-rust/src/child.rs#L18)
- [module `ikarita-reader-rust::request::follow`](follow.md) · approximate · 10 relations of parts inside · [`crates/reader-rust/src/request/follow/index.rs:13`](../../../../../crates/reader-rust/src/request/follow/index.rs#L13)
- [module `ikarita-reader-rust::request::schema`](schema.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/request/schema.rs:9`](../../../../../crates/reader-rust/src/request/schema.rs#L9)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__child["module child"]:::outside
  crate__ikarita_reader_rust__patterns["module patterns"]:::outside
  crate__ikarita_reader_rust__request__follow["module follow"]
  crate__ikarita_reader_rust__request__outline["module outline"]:::this
  crate__ikarita_reader_rust__request__schema["module schema"]
  crate__ikarita_reader_rust__request__words["module words"]
  crate__ikarita_reader_rust__source["module source"]:::outside
  crate__ikarita_reader_rust__child -.-> crate__ikarita_reader_rust__request__outline
  crate__ikarita_reader_rust__request__follow -.-> crate__ikarita_reader_rust__request__outline
  crate__ikarita_reader_rust__request__outline -.-> crate__ikarita_model
  crate__ikarita_reader_rust__request__outline -.-> crate__ikarita_reader_rust__patterns
  crate__ikarita_reader_rust__request__outline -.-> crate__ikarita_reader_rust__request__words
  crate__ikarita_reader_rust__request__outline -.-> crate__ikarita_reader_rust__source
  crate__ikarita_reader_rust__request__schema -.-> crate__ikarita_reader_rust__request__outline
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 8 parts inside, 4 related parts outside and 35 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-rust::request::outline::expr`](outline/expr.md) · The steps of the expressions of a function (33d, "How a call is followed"). · uses 8, used by 0

### Row 2

- [module `ikarita-reader-rust::request::outline::body`](outline/body.md) · The body of one function in the outline (33d, "How a call is followed"): its steps, its variables and the patterns that give a variable its value. · uses 6, used by 3
- [module `ikarita-reader-rust::request::outline::flow`](outline/flow.md) · The expressions of a function that choose, repeat or end (33d). · uses 4, used by 1
- [module `ikarita-reader-rust::request::outline::items`](outline/items.md) · The items of the outline (33d): the functions, the types, the constants and the macros of a file, also of the modules written inside it. · uses 6, used by 1
- [module `ikarita-reader-rust::request::outline::other_routes`](outline/other_routes.md) · The route calls of axum that the reader does not know (33d, "The routes"): the map must say that an address can be missing. · uses 4, used by 1

### Row 3

- [module `ikarita-reader-rust::request::outline::around`](outline/around.md) · The type, the trait and the type parameters around a function of the outline, and the types as the code writes them (33d). · uses 1, used by 6
- [module `ikarita-reader-rust::request::outline::macros`](outline/macros.md) · The macros of the outline (33d, "How a call is followed"): what a `macro_rules!` item holds, and the calls inside a macro call whose tokens are no Rust expressions. · uses 3, used by 2
- [module `ikarita-reader-rust::request::outline::text`](outline/text.md) · The fixed texts of the code (33d, "The tables"): a string, `concat!`, `format!` and a sum of strings, with a hole for each part that the reader does not know, and with the names of the constants in it. · uses 3, used by 4
