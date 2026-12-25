---
type: Part
title: "module ikarita-reader-rust::request::sql::words"
description: "The words of an SQL text: the names with no quotes and no schema, and the signs."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-rust`](../../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::request`](../../request.md) › [module `ikarita-reader-rust::request::sql`](../sql.md) › module `ikarita-reader-rust::request::sql::words`

# module `ikarita-reader-rust::request::sql::words`

- Kind: module
- Code: [`crates/reader-rust/src/request/sql/words.rs`](../../../../../../crates/reader-rust/src/request/sql/words.rs)

## What it does

> The words of an SQL text: the names with no quotes and no schema, and
> the signs. The texts in quotes and the comments give nothing.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line · [`crates/reader-rust/src/request/sql/words.rs:4`](../../../../../../crates/reader-rust/src/request/sql/words.rs#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__request__sql__words["module words"]:::this
  crate__ikarita_reader_rust__request__sql__words -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
