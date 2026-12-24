---
type: Part
title: "module ikarita-model::package"
description: "The facts of the readers that the core joins after the parts (21a, 21c): a package of the catalog that a part declares or uses, an environment variable that a part reads, and the code that a job runs."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-model`](../ikarita-model.md) › module `ikarita-model::package`

# module `ikarita-model::package`

- Kind: module
- Code: [`crates/model/src/package.rs`](../../../../crates/model/src/package.rs)

## What it does

> The facts of the readers that the core joins after the parts (21a,
> 21c): a package of the catalog that a part declares or uses, an
> environment variable that a part reads, and the code that a job runs.
> They are facts of the boundary, not keys of the map data.

## Entry points and pages

None.

## Uses

- [module `ikarita-model::map`](map.md) · approximate · `use` line · [`crates/model/src/package.rs:6`](../../../../crates/model/src/package.rs#L6)
- [module `ikarita-model::stable_name`](stable_name.md) · approximate · `use` line · [`crates/model/src/package.rs:7`](../../../../crates/model/src/package.rs#L7)
- [module `ikarita-model::values`](values.md) · approximate · `use` line · [`crates/model/src/package.rs:8`](../../../../crates/model/src/package.rs#L8)

Indirect: 3 more parts, through the parts above.

## Used by

- [module `ikarita-model::boundary`](boundary.md) · approximate · `use` line · [`crates/model/src/boundary.rs:22`](../../../../crates/model/src/boundary.rs#L22)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__boundary["module boundary"]
  crate__ikarita_model__map["module map"]
  crate__ikarita_model__package["module package"]:::this
  crate__ikarita_model__stable_Uname["module stable_name"]
  crate__ikarita_model__values["module values"]
  crate__ikarita_model__boundary -.-> crate__ikarita_model__package
  crate__ikarita_model__package -.-> crate__ikarita_model__map
  crate__ikarita_model__package -.-> crate__ikarita_model__stable_Uname
  crate__ikarita_model__package -.-> crate__ikarita_model__values
  classDef this stroke-width:3px
```
