---
type: Part
title: "module ikarita-reader-go::request::reach"
description: "What a request can reach from its handler (33e): the functions, and the tables and the templates of each one."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-go`](../../ikarita-reader-go.md) › [module `ikarita-reader-go::request`](../request.md) › module `ikarita-reader-go::request::reach`

# module `ikarita-reader-go::request::reach`

- Kind: module
- Code: [`crates/reader-go/src/request/reach.rs`](../../../../../crates/reader-go/src/request/reach.rs)

## What it does

> What a request can reach from its handler (33e): the functions, and the
> tables and the templates of each one.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`crates/reader-go/src/request/reach.rs:8`](../../../../../crates/reader-go/src/request/reach.rs#L8)
- [module `ikarita-reader-go::request::gorm`](gorm.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-go/src/request/reach.rs:10`](../../../../../crates/reader-go/src/request/reach.rs#L10)
- [module `ikarita-reader-go::request::handlers`](handlers.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-go/src/request/reach.rs:11`](../../../../../crates/reader-go/src/request/reach.rs#L11)
- [module `ikarita-reader-go::request::outline`](outline.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`crates/reader-go/src/request/reach.rs:12`](../../../../../crates/reader-go/src/request/reach.rs#L12)
- [module `ikarita-reader-go::request::templates`](templates.md) · approximate · `use` line · [`crates/reader-go/src/request/reach.rs:13`](../../../../../crates/reader-go/src/request/reach.rs#L13)
- [module `ikarita-reader-go::request::values`](values.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-go/src/request/reach.rs:14`](../../../../../crates/reader-go/src/request/reach.rs#L14)

Indirect: 5 more parts, through the parts above.

## Used by

None.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 2 parts inside, 5 related parts outside and 6 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_go__request__gorm["module gorm"]:::outside
  crate__ikarita_reader_go__request__handlers["module handlers"]:::outside
  crate__ikarita_reader_go__request__outline["module outline"]:::outside
  crate__ikarita_reader_go__request__values["module values"]:::outside
  subgraph crate__ikarita_reader_go__request__reach ["module reach"]
    crate__ikarita_reader_go__request__reach__kept["module kept"]
    crate__ikarita_reader_go__request__reach__schema["module schema"]
  end
  crate__ikarita_reader_go__request__reach__kept -.-> crate__ikarita_reader_go__request__handlers
  crate__ikarita_reader_go__request__reach__kept -.-> crate__ikarita_reader_go__request__outline
  crate__ikarita_reader_go__request__reach__kept -.-> crate__ikarita_reader_go__request__values
  crate__ikarita_reader_go__request__reach__schema -.-> crate__ikarita_model
  crate__ikarita_reader_go__request__reach__schema -.-> crate__ikarita_reader_go__request__gorm
  crate__ikarita_reader_go__request__reach__schema -.-> crate__ikarita_reader_go__request__outline
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-go::request::reach::kept`](reach/kept.md) · Finds the functions that a variable of a Go package keeps in a list or a map, so that the map shows, as approximate, what a request can run through it. · uses 3, used by 0
- [module `ikarita-reader-go::request::reach::schema`](reach/schema.md) · Reads the tables that a Go repository makes, and finds the ones that a query names and that nothing makes. · uses 3, used by 0
