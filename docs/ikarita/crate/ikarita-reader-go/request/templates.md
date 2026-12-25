---
type: Part
title: "module ikarita-reader-go::request::templates"
description: "The templates of the Go code (33e, \"The pages\"): the ones of `html/template`, by the name that the code gives, and the ones of templ."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-go`](../../ikarita-reader-go.md) › [module `ikarita-reader-go::request`](../request.md) › module `ikarita-reader-go::request::templates`

# module `ikarita-reader-go::request::templates`

- Kind: module
- Code: [`crates/reader-go/src/request/templates.rs`](../../../../../crates/reader-go/src/request/templates.rs)

## What it does

> The templates of the Go code (33e, "The pages"): the ones of
> `html/template`, by the name that the code gives, and the ones of templ.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-go/src/request/templates.rs:8`](../../../../../crates/reader-go/src/request/templates.rs#L8)
- [module `ikarita-reader-go::request::index`](~69ndex.md) · approximate · 1 relation of a part inside · [`crates/reader-go/src/request/templates/names.rs:6`](../../../../../crates/reader-go/src/request/templates/names.rs#L6)
- [module `ikarita-reader-go::request::outline`](outline.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-go/src/request/templates.rs:10`](../../../../../crates/reader-go/src/request/templates.rs#L10)
- [module `ikarita-reader-go::request::texts`](texts.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-go/src/request/templates.rs:11`](../../../../../crates/reader-go/src/request/templates.rs#L11)
- [module `ikarita-reader-go::request::values`](values.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-go/src/request/templates.rs:12`](../../../../../crates/reader-go/src/request/templates.rs#L12)
- [module `ikarita-reader-go::request::words`](words.md) · approximate · 1 relation of a part inside · [`crates/reader-go/src/request/templates/names.rs:10`](../../../../../crates/reader-go/src/request/templates/names.rs#L10)

Indirect: 3 more parts, through the parts above.

## Used by

- [module `ikarita-reader-go::request::reach`](reach.md) · approximate · `use` line · [`crates/reader-go/src/request/reach.rs:13`](../../../../../crates/reader-go/src/request/reach.rs#L13)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 1 part inside, 5 related parts outside and 5 relations.

```mermaid
flowchart TB
  crate__ikarita_reader_go__request___T69ndex["module index"]:::outside
  crate__ikarita_reader_go__request__outline["module outline"]:::outside
  crate__ikarita_reader_go__request__texts["module texts"]:::outside
  crate__ikarita_reader_go__request__values["module values"]:::outside
  crate__ikarita_reader_go__request__words["module words"]:::outside
  subgraph crate__ikarita_reader_go__request__templates ["module templates"]
    crate__ikarita_reader_go__request__templates__names["module names"]
  end
  crate__ikarita_reader_go__request__templates__names -.-> crate__ikarita_reader_go__request___T69ndex
  crate__ikarita_reader_go__request__templates__names -.-> crate__ikarita_reader_go__request__outline
  crate__ikarita_reader_go__request__templates__names -.-> crate__ikarita_reader_go__request__texts
  crate__ikarita_reader_go__request__templates__names -.-> crate__ikarita_reader_go__request__values
  crate__ikarita_reader_go__request__templates__names -.-> crate__ikarita_reader_go__request__words
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-go::request::templates::names`](templates/names.md) · The names of the templates that a call gives to `html/template`, Gin and Echo. · uses 5, used by 0
