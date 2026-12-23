---
type: Part
title: "module ikarita-model::check::part"
description: "The rules of one part of the map data (02a, 02b, 02c): its tree, its role, its description, its lists, its span and its files."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-model`](../../ikarita-model.md) › [module `ikarita-model::check`](../check.md) › module `ikarita-model::check::part`

# module `ikarita-model::check::part`

- Kind: module
- Code: [`crates/model/src/check/part.rs`](../../../../../crates/model/src/check/part.rs)

## What it does

> The rules of one part of the map data (02a, 02b, 02c): its tree, its
> role, its description, its lists, its span and its files.

## Entry points and pages

None.

## Uses

- [module `ikarita-model::description`](../description.md) · approximate · `use` line · [`crates/model/src/check/part.rs:7`](../../../../../crates/model/src/check/part.rs#L7)
- [module `ikarita-model::map`](../map.md) · approximate · `use` line · [`crates/model/src/check/part.rs:8`](../../../../../crates/model/src/check/part.rs#L8)
- [module `ikarita-model::path`](../path.md) · approximate · `use` line · [`crates/model/src/check/part.rs:9`](../../../../../crates/model/src/check/part.rs#L9)
- [module `ikarita-model::stable_name`](../stable_name.md) · approximate · `use` line · [`crates/model/src/check/part.rs:10`](../../../../../crates/model/src/check/part.rs#L10)
- [module `ikarita-model::values`](../values.md) · approximate · `use` line, path in the code · [`crates/model/src/check/part.rs:11`](../../../../../crates/model/src/check/part.rs#L11)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__check__part["module part"]:::this
  crate__ikarita_model__description["module description"]:::outside
  crate__ikarita_model__map["module map"]:::outside
  crate__ikarita_model__path["module path"]:::outside
  crate__ikarita_model__stable_Uname["module stable_name"]:::outside
  crate__ikarita_model__values["module values"]:::outside
  crate__ikarita_model__check__part -.-> crate__ikarita_model__description
  crate__ikarita_model__check__part -.-> crate__ikarita_model__map
  crate__ikarita_model__check__part -.-> crate__ikarita_model__path
  crate__ikarita_model__check__part -.-> crate__ikarita_model__stable_Uname
  crate__ikarita_model__check__part -.-> crate__ikarita_model__values
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
