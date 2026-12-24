---
type: Part
title: "module ikarita-model::table_use"
description: "The use of a table by the code (33d, \"The data\"): which function reads or writes which table, for the data of a request."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-model`](../ikarita-model.md) › module `ikarita-model::table_use`

# module `ikarita-model::table_use`

- Kind: module
- Code: [`crates/model/src/table_use.rs`](../../../../crates/model/src/table_use.rs)

## What it does

> The use of a table by the code (33d, "The data"): which function reads
> or writes which table, for the data of a request.

## Entry points and pages

None.

## Uses

- [module `ikarita-model::map`](map.md) · approximate · `use` line · [`crates/model/src/table_use.rs:4`](../../../../crates/model/src/table_use.rs#L4)
- [module `ikarita-model::request_path`](request_path.md) · approximate · `use` line · [`crates/model/src/table_use.rs:5`](../../../../crates/model/src/table_use.rs#L5)

Indirect: 5 more parts, through the parts above.

## Used by

- [module `ikarita-model::boundary`](boundary.md) · approximate · `use` line · [`crates/model/src/boundary.rs:26`](../../../../crates/model/src/boundary.rs#L26)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__boundary["module boundary"]
  crate__ikarita_model__map["module map"]
  crate__ikarita_model__request_Upath["module request_path"]
  crate__ikarita_model__table_Uuse["module table_use"]:::this
  crate__ikarita_model__boundary -.-> crate__ikarita_model__table_Uuse
  crate__ikarita_model__table_Uuse -.-> crate__ikarita_model__map
  crate__ikarita_model__table_Uuse -.-> crate__ikarita_model__request_Upath
  classDef this stroke-width:3px
```
