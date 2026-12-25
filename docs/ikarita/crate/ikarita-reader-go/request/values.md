---
type: Part
title: "module ikarita-reader-go::request::values"
description: "What each step of a function is, by the types that the code writes (33e, \"How the reader works\")."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-go`](../../ikarita-reader-go.md) › [module `ikarita-reader-go::request`](../request.md) › module `ikarita-reader-go::request::values`

# module `ikarita-reader-go::request::values`

- Kind: module
- Code: [`crates/reader-go/src/request/values.rs`](../../../../../crates/reader-go/src/request/values.rs)

## What it does

> What each step of a function is, by the types that the code writes
> (33e, "How the reader works").

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-go::request::handlers`](handlers.md) · approximate · `use` line · [`crates/reader-go/src/request/values.rs:8`](../../../../../crates/reader-go/src/request/values.rs#L8)
- [module `ikarita-reader-go::request::index`](~69ndex.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-go/src/request/values.rs:9`](../../../../../crates/reader-go/src/request/values.rs#L9)
- [module `ikarita-reader-go::request::outline`](outline.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-go/src/request/values.rs:10`](../../../../../crates/reader-go/src/request/values.rs#L10)
- [module `ikarita-reader-go::request::words`](words.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/values.rs:11`](../../../../../crates/reader-go/src/request/values.rs#L11)

Indirect: 3 more parts, through the parts above.

## Used by

- [module `ikarita-reader-go::request::folder_texts`](folder_texts.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/folder_texts.rs:9`](../../../../../crates/reader-go/src/request/folder_texts.rs#L9)
- [module `ikarita-reader-go::request::gorm`](gorm.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-go/src/request/gorm.rs:11`](../../../../../crates/reader-go/src/request/gorm.rs#L11)
- [module `ikarita-reader-go::request::handlers`](handlers.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/handlers.rs:7`](../../../../../crates/reader-go/src/request/handlers.rs#L7)
- [module `ikarita-reader-go::request::reach`](reach.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-go/src/request/reach.rs:14`](../../../../../crates/reader-go/src/request/reach.rs#L14)
- [module `ikarita-reader-go::request::routers`](routers.md) · approximate · `use` line, and 4 relations of parts inside · [`crates/reader-go/src/request/routers.rs:13`](../../../../../crates/reader-go/src/request/routers.rs#L13)
- [module `ikarita-reader-go::request::templates`](templates.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-go/src/request/templates.rs:12`](../../../../../crates/reader-go/src/request/templates.rs#L12)
- [module `ikarita-reader-go::request::texts`](texts.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/texts.rs:11`](../../../../../crates/reader-go/src/request/texts.rs#L11)

Indirect: 1 more part, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  crate__ikarita_reader_go__request___T69ndex["module index"]:::outside
  crate__ikarita_reader_go__request__outline["module outline"]:::outside
  subgraph crate__ikarita_reader_go__request__values ["module values"]
    crate__ikarita_reader_go__request__values__interfaces["module interfaces"]
  end
  crate__ikarita_reader_go__request__values__interfaces -.-> crate__ikarita_reader_go__request___T69ndex
  crate__ikarita_reader_go__request__values__interfaces -.-> crate__ikarita_reader_go__request__outline
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-go::request::values::interfaces`](values/interfaces.md) · The functions behind a method of an interface: each type of the repository that has the methods that the interface asks. · uses 2, used by 0
