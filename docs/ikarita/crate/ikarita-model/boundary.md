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

- [module `ikarita-model::address`](address.md) · approximate · `use` line · [`crates/model/src/boundary.rs:15`](../../../../crates/model/src/boundary.rs#L15)
- [module `ikarita-model::comments`](comments.md) · approximate · `use` line · [`crates/model/src/boundary.rs:17`](../../../../crates/model/src/boundary.rs#L17)
- [module `ikarita-model::description`](description.md) · approximate · `use` line · [`crates/model/src/boundary.rs:18`](../../../../crates/model/src/boundary.rs#L18)
- [module `ikarita-model::folder_part`](folder_part.md) · approximate · `use` line · [`crates/model/src/boundary.rs:19`](../../../../crates/model/src/boundary.rs#L19)
- [module `ikarita-model::kind`](kind.md) · approximate · `use` line, path in the code · [`crates/model/src/boundary.rs:20`](../../../../crates/model/src/boundary.rs#L20)
- [module `ikarita-model::map`](map.md) · approximate · `use` line · [`crates/model/src/boundary.rs:21`](../../../../crates/model/src/boundary.rs#L21)
- [module `ikarita-model::package`](package.md) · approximate · `use` line · [`crates/model/src/boundary.rs:22`](../../../../crates/model/src/boundary.rs#L22)
- [module `ikarita-model::parse`](parse.md) · approximate · `use` line · [`crates/model/src/boundary.rs:23`](../../../../crates/model/src/boundary.rs#L23)
- [module `ikarita-model::request_path`](request_path.md) · approximate · `use` line · [`crates/model/src/boundary.rs:25`](../../../../crates/model/src/boundary.rs#L25)
- [module `ikarita-model::runner`](runner.md) · approximate · `use` line, path in the code · [`crates/model/src/boundary.rs:27`](../../../../crates/model/src/boundary.rs#L27)
- [module `ikarita-model::stable_name`](stable_name.md) · approximate · `use` line · [`crates/model/src/boundary.rs:28`](../../../../crates/model/src/boundary.rs#L28)
- [module `ikarita-model::table_use`](table_use.md) · approximate · `use` line · [`crates/model/src/boundary.rs:29`](../../../../crates/model/src/boundary.rs#L29)
- [module `ikarita-model::values`](values.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/model/src/boundary.rs:30`](../../../../crates/model/src/boundary.rs#L30)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 3 parts inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  crate__ikarita_model__values["module values"]:::outside
  subgraph crate__ikarita_model__boundary ["module boundary"]
    crate__ikarita_model__boundary__from_Ufiles["module from_files"]
    crate__ikarita_model__boundary__order["module order"]
    crate__ikarita_model__boundary__shared["module shared"]
  end
  crate__ikarita_model__boundary__from_Ufiles -.-> crate__ikarita_model__values
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-model::boundary::from_files`](boundary/from_files.md) · Names a manifest that a reader read without the command of its language, so that the command map can say it. · uses 1, used by 0
- [module `ikarita-model::boundary::order`](boundary/order.md) · The order of the lists of the reader boundary (03a). · uses 0, used by 0
- [module `ikarita-model::boundary::shared`](boundary/shared.md) · The used end of a fact "uses" (03a): a part of the same reader, or the shared name of a part of another one. · uses 0, used by 0
