---
type: Part
title: "module ikarita-reader-go::request::words"
description: "The names of the Go libraries that the path of a request knows (33e, \"What the first release reads\")."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-go`](../../ikarita-reader-go.md) › [module `ikarita-reader-go::request`](../request.md) › module `ikarita-reader-go::request::words`

# module `ikarita-reader-go::request::words`

- Kind: module
- Code: [`crates/reader-go/src/request/words.rs`](../../../../../crates/reader-go/src/request/words.rs)

## What it does

> The names of the Go libraries that the path of a request knows (33e,
> "What the first release reads").

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-go::patterns`](../patterns.md) · approximate · `use` line · [`crates/reader-go/src/request/words.rs:4`](../../../../../crates/reader-go/src/request/words.rs#L4)

## Used by

- [module `ikarita-reader-go::request::gorm`](gorm.md) · approximate · `use` line · [`crates/reader-go/src/request/gorm.rs:12`](../../../../../crates/reader-go/src/request/gorm.rs#L12)
- [module `ikarita-reader-go::request::routers`](routers.md) · approximate · `use` line, path in the code, and 5 relations of parts inside · [`crates/reader-go/src/request/routers.rs:14`](../../../../../crates/reader-go/src/request/routers.rs#L14)
- [module `ikarita-reader-go::request::templates`](templates.md) · approximate · 1 relation of a part inside · [`crates/reader-go/src/request/templates/names.rs:10`](../../../../../crates/reader-go/src/request/templates/names.rs#L10)
- [module `ikarita-reader-go::request::values`](values.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/values.rs:11`](../../../../../crates/reader-go/src/request/values.rs#L11)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go__patterns["module patterns"]:::outside
  crate__ikarita_reader_go__request__gorm["module gorm"]
  crate__ikarita_reader_go__request__routers["module routers"]
  crate__ikarita_reader_go__request__templates["module templates"]
  crate__ikarita_reader_go__request__values["module values"]
  crate__ikarita_reader_go__request__words["module words"]:::this
  crate__ikarita_reader_go__request__gorm -.-> crate__ikarita_reader_go__request__words
  crate__ikarita_reader_go__request__routers -.-> crate__ikarita_reader_go__request__words
  crate__ikarita_reader_go__request__templates -.-> crate__ikarita_reader_go__request__words
  crate__ikarita_reader_go__request__values -.-> crate__ikarita_reader_go__request__words
  crate__ikarita_reader_go__request__words -.-> crate__ikarita_reader_go__patterns
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
