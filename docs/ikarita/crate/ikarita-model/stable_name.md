---
type: Part
title: "module ikarita-model::stable_name"
description: "The stable names of the parts (02d, D34): the grammar, the crate key, the folders."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-model`](../ikarita-model.md) › module `ikarita-model::stable_name`

# module `ikarita-model::stable_name`

- Kind: module
- Code: [`crates/model/src/stable_name.rs`](../../../../crates/model/src/stable_name.rs)

## What it does

> The stable names of the parts (02d, D34): the grammar, the crate key,
> the folders. The tool never takes a stable name apart: it only makes
> one, compares two for equality and sorts them.

## Entry points and pages

None.

## Uses

- [module `ikarita-model::kind`](kind.md) · approximate · `use` line · [`crates/model/src/stable_name.rs:9`](../../../../crates/model/src/stable_name.rs#L9)
- [module `ikarita-model::path`](path.md) · approximate · path in the code · [`crates/model/src/stable_name.rs:216`](../../../../crates/model/src/stable_name.rs#L216)
- [module `ikarita-model::values`](values.md) · approximate · `use` line, path in the code · [`crates/model/src/stable_name.rs:10`](../../../../crates/model/src/stable_name.rs#L10)

## Used by

- [module `ikarita-model::boundary`](boundary.md) · approximate · `use` line · [`crates/model/src/boundary.rs:20`](../../../../crates/model/src/boundary.rs#L20)
- [module `ikarita-model::check`](check.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/model/src/check.rs:12`](../../../../crates/model/src/check.rs#L12)
- [module `ikarita-model::map`](map.md) · approximate · `use` line · [`crates/model/src/map.rs:11`](../../../../crates/model/src/map.rs#L11)
- [module `ikarita-model::package`](package.md) · approximate · `use` line · [`crates/model/src/package.rs:7`](../../../../crates/model/src/package.rs#L7)
- [module `ikarita-model::runner`](runner.md) · approximate · `use` line · [`crates/model/src/runner.rs:7`](../../../../crates/model/src/runner.rs#L7)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__boundary["module boundary"]
  crate__ikarita_model__check["module check"]
  crate__ikarita_model__kind["module kind"]
  crate__ikarita_model__map["module map"]
  crate__ikarita_model__package["module package"]
  crate__ikarita_model__path["module path"]
  crate__ikarita_model__runner["module runner"]
  crate__ikarita_model__stable_Uname["module stable_name"]:::this
  crate__ikarita_model__values["module values"]
  crate__ikarita_model__boundary -.-> crate__ikarita_model__stable_Uname
  crate__ikarita_model__check -.-> crate__ikarita_model__stable_Uname
  crate__ikarita_model__map -.-> crate__ikarita_model__stable_Uname
  crate__ikarita_model__package -.-> crate__ikarita_model__stable_Uname
  crate__ikarita_model__runner -.-> crate__ikarita_model__stable_Uname
  crate__ikarita_model__stable_Uname -.-> crate__ikarita_model__kind
  crate__ikarita_model__stable_Uname -.-> crate__ikarita_model__path
  crate__ikarita_model__stable_Uname -.-> crate__ikarita_model__values
  classDef this stroke-width:3px
```
