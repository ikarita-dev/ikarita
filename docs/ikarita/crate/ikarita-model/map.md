---
type: Part
title: "module ikarita-model::map"
description: "The map data (02a, 02b, 02c): the one document that holds the model."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-model`](../ikarita-model.md) › module `ikarita-model::map`

# module `ikarita-model::map`

- Kind: module
- Code: [`crates/model/src/map.rs`](../../../../crates/model/src/map.rs)

## What it does

> The map data (02a, 02b, 02c): the one document that holds the model.
> The fields are in the order of the JSON keys of 02c, and each key is
> always present, also when its value is null.

## Entry points and pages

None.

## Uses

- [module `ikarita-model::kind`](kind.md) · approximate · `use` line · [`crates/model/src/map.rs:10`](../../../../crates/model/src/map.rs#L10)
- [module `ikarita-model::stable_name`](stable_name.md) · approximate · `use` line · [`crates/model/src/map.rs:11`](../../../../crates/model/src/map.rs#L11)
- [module `ikarita-model::values`](values.md) · approximate · `use` line · [`crates/model/src/map.rs:12`](../../../../crates/model/src/map.rs#L12)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-model::boundary`](boundary.md) · approximate · `use` line · [`crates/model/src/boundary.rs:16`](../../../../crates/model/src/boundary.rs#L16)
- [module `ikarita-model::check`](check.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/model/src/check.rs:10`](../../../../crates/model/src/check.rs#L10)
- [module `ikarita-model::json`](json.md) · approximate · `use` line · [`crates/model/src/json.rs:17`](../../../../crates/model/src/json.rs#L17)
- [module `ikarita-model::pattern`](pattern.md) · approximate · `use` line · [`crates/model/src/pattern.rs:7`](../../../../crates/model/src/pattern.rs#L7)
- [module `ikarita-model::runner`](runner.md) · approximate · `use` line · [`crates/model/src/runner.rs:5`](../../../../crates/model/src/runner.rs#L5)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__boundary["module boundary"]
  crate__ikarita_model__check["module check"]
  crate__ikarita_model__json["module json"]
  crate__ikarita_model__kind["module kind"]
  crate__ikarita_model__map["module map"]:::this
  crate__ikarita_model__pattern["module pattern"]
  crate__ikarita_model__runner["module runner"]
  crate__ikarita_model__stable_Uname["module stable_name"]
  crate__ikarita_model__values["module values"]
  crate__ikarita_model__boundary -.-> crate__ikarita_model__map
  crate__ikarita_model__check -.-> crate__ikarita_model__map
  crate__ikarita_model__json -.-> crate__ikarita_model__map
  crate__ikarita_model__map -.-> crate__ikarita_model__kind
  crate__ikarita_model__map -.-> crate__ikarita_model__stable_Uname
  crate__ikarita_model__map -.-> crate__ikarita_model__values
  crate__ikarita_model__pattern -.-> crate__ikarita_model__map
  crate__ikarita_model__runner -.-> crate__ikarita_model__map
  classDef this stroke-width:3px
```
