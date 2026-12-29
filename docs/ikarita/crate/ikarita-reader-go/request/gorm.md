---
type: Part
title: "module ikarita-reader-go::request::gorm"
description: "The tables of GORM (33e, \"The tables\"): the model of a call, and the name of its table."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-go`](../../ikarita-reader-go.md) › [module `ikarita-reader-go::request`](../request.md) › module `ikarita-reader-go::request::gorm`

# module `ikarita-reader-go::request::gorm`

- Kind: module
- Code: [`crates/reader-go/src/request/gorm.rs`](../../../../../crates/reader-go/src/request/gorm.rs)

## What it does

> The tables of GORM (33e, "The tables"): the model of a call, and the
> name of its table.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/gorm.rs:6`](../../../../../crates/reader-go/src/request/gorm.rs#L6)
- [module `ikarita-reader-go::request::index`](~69ndex.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/gorm.rs:8`](../../../../../crates/reader-go/src/request/gorm.rs#L8)
- [module `ikarita-reader-go::request::outline`](outline.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-go/src/request/gorm.rs:9`](../../../../../crates/reader-go/src/request/gorm.rs#L9)
- [module `ikarita-reader-go::request::texts`](texts.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-go/src/request/gorm.rs:10`](../../../../../crates/reader-go/src/request/gorm.rs#L10)
- [module `ikarita-reader-go::request::values`](values.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-go/src/request/gorm.rs:11`](../../../../../crates/reader-go/src/request/gorm.rs#L11)
- [module `ikarita-reader-go::request::words`](words.md) · approximate · `use` line · [`crates/reader-go/src/request/gorm.rs:12`](../../../../../crates/reader-go/src/request/gorm.rs#L12)

Indirect: 3 more parts, through the parts above.

## Used by

- [module `ikarita-reader-go::request::reach`](reach.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-go/src/request/reach.rs:10`](../../../../../crates/reader-go/src/request/reach.rs#L10)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 1 part inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  crate__ikarita_reader_go__request__outline["module outline"]:::outside
  crate__ikarita_reader_go__request__texts["module texts"]:::outside
  crate__ikarita_reader_go__request__values["module values"]:::outside
  subgraph crate__ikarita_reader_go__request__gorm ["module gorm"]
    crate__ikarita_reader_go__request__gorm__names["module names"]
  end
  crate__ikarita_reader_go__request__gorm__names -.-> crate__ikarita_reader_go__request__outline
  crate__ikarita_reader_go__request__gorm__names -.-> crate__ikarita_reader_go__request__texts
  crate__ikarita_reader_go__request__gorm__names -.-> crate__ikarita_reader_go__request__values
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-go::request::gorm::names`](gorm/names.md) · The name of the table of a model of GORM. · uses 3, used by 0
