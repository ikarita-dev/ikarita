---
type: Part
title: "module ikarita-model::request_path"
description: "The path of one request from its route to each file that it uses (33b, \"Release C\"): the steps that a reader gives, which the core follows back from a file to the routes."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-model`](../ikarita-model.md) › module `ikarita-model::request_path`

# module `ikarita-model::request_path`

- Kind: module
- Code: [`crates/model/src/request_path.rs`](../../../../crates/model/src/request_path.rs)

## What it does

> The path of one request from its route to each file that it uses (33b, "Release C"): the steps that a reader gives, which the core follows back from a file to the routes.

## Entry points and pages

None.

## Uses

- [module `ikarita-model::map`](map.md) · approximate · `use` line · [`crates/model/src/request_path.rs:3`](../../../../crates/model/src/request_path.rs#L3)
- [module `ikarita-model::stable_name`](stable_name.md) · approximate · `use` line · [`crates/model/src/request_path.rs:4`](../../../../crates/model/src/request_path.rs#L4)

Indirect: 4 more parts, through the parts above.

## Used by

- [module `ikarita-model::boundary`](boundary.md) · approximate · `use` line · [`crates/model/src/boundary.rs:23`](../../../../crates/model/src/boundary.rs#L23)
- [module `ikarita-model::table_use`](table_use.md) · approximate · `use` line · [`crates/model/src/table_use.rs:5`](../../../../crates/model/src/table_use.rs#L5)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__boundary["module boundary"]
  crate__ikarita_model__map["module map"]
  crate__ikarita_model__request_Upath["module request_path"]:::this
  crate__ikarita_model__stable_Uname["module stable_name"]
  crate__ikarita_model__table_Uuse["module table_use"]
  crate__ikarita_model__boundary -.-> crate__ikarita_model__request_Upath
  crate__ikarita_model__request_Upath -.-> crate__ikarita_model__map
  crate__ikarita_model__request_Upath -.-> crate__ikarita_model__stable_Uname
  crate__ikarita_model__table_Uuse -.-> crate__ikarita_model__request_Upath
  classDef this stroke-width:3px
```
