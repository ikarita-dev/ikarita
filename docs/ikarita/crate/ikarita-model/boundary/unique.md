---
type: Part
title: "module ikarita-model::boundary::unique"
description: "The check that no two parts of the facts have the same stable name."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-model`](../../ikarita-model.md) › [module `ikarita-model::boundary`](../boundary.md) › module `ikarita-model::boundary::unique`

# module `ikarita-model::boundary::unique`

- Kind: module
- Code: [`crates/model/src/boundary/unique.rs`](../../../../../crates/model/src/boundary/unique.rs)

## What it does

> The check that no two parts of the facts have the same stable name.

## Entry points and pages

None.

## Uses

- [module `ikarita-model::map`](../map.md) · approximate · `use` line · [`crates/model/src/boundary/unique.rs:6`](../../../../../crates/model/src/boundary/unique.rs#L6)
- [module `ikarita-model::runner`](../runner.md) · approximate · `use` line, path in the code · [`crates/model/src/boundary/unique.rs:7`](../../../../../crates/model/src/boundary/unique.rs#L7)
- [module `ikarita-model::stable_name`](../stable_name.md) · approximate · `use` line · [`crates/model/src/boundary/unique.rs:8`](../../../../../crates/model/src/boundary/unique.rs#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__boundary__unique["module unique"]:::this
  crate__ikarita_model__map["module map"]:::outside
  crate__ikarita_model__runner["module runner"]:::outside
  crate__ikarita_model__stable_Uname["module stable_name"]:::outside
  crate__ikarita_model__boundary__unique -.-> crate__ikarita_model__map
  crate__ikarita_model__boundary__unique -.-> crate__ikarita_model__runner
  crate__ikarita_model__boundary__unique -.-> crate__ikarita_model__stable_Uname
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
