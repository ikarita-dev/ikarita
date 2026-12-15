---
type: Part
title: "module ikarita-model::boundary"
description: "The reader boundary (03a): what a reader receives (`Tree`), what it gives back (`Facts`), and the trait `Reader`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-model`](../ikarita-model.md) › module `ikarita-model::boundary`

# module `ikarita-model::boundary`

- Kind: module
- Code: [`crates/model/src/boundary.rs`](../../../../crates/model/src/boundary.rs)

## What it does

> The reader boundary (03a): what a reader receives (`Tree`), what it
> gives back (`Facts`), and the trait `Reader`. The shapes of `Place`,
> `Span`, `Text`, `Fact`, `EntryPoint`, `Page` and `NotLookedFor` are
> those of the map data.
>
> A reader gives its lists in the order of 03a: a text in byte order, a
> machine value in the order of its table in the model; `Facts::sort`
> puts them in that order. The core sorts each list
> again.

## Entry points and pages

None.

## Uses

- [module `ikarita-model::map`](map.md) · approximate · `use` line · [`crates/model/src/boundary.rs:15`](../../../../crates/model/src/boundary.rs#L15)
- [module `ikarita-model::parse`](parse.md) · approximate · `use` line · [`crates/model/src/boundary.rs:16`](../../../../crates/model/src/boundary.rs#L16)
- [module `ikarita-model::runner`](runner.md) · approximate · `use` line, path in the code · [`crates/model/src/boundary.rs:17`](../../../../crates/model/src/boundary.rs#L17)
- [module `ikarita-model::stable_name`](stable_name.md) · approximate · `use` line · [`crates/model/src/boundary.rs:18`](../../../../crates/model/src/boundary.rs#L18)
- [module `ikarita-model::values`](values.md) · approximate · `use` line · [`crates/model/src/boundary.rs:19`](../../../../crates/model/src/boundary.rs#L19)

Indirect: 1 more part, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__boundary["module boundary"]:::this
  crate__ikarita_model__map["module map"]
  crate__ikarita_model__parse["module parse"]
  crate__ikarita_model__runner["module runner"]
  crate__ikarita_model__stable_Uname["module stable_name"]
  crate__ikarita_model__values["module values"]
  crate__ikarita_model__boundary -.-> crate__ikarita_model__map
  crate__ikarita_model__boundary -.-> crate__ikarita_model__parse
  crate__ikarita_model__boundary -.-> crate__ikarita_model__runner
  crate__ikarita_model__boundary -.-> crate__ikarita_model__stable_Uname
  crate__ikarita_model__boundary -.-> crate__ikarita_model__values
  classDef this stroke-width:3px
```
