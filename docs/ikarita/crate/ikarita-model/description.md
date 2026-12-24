---
type: Part
title: "module ikarita-model::description"
description: "The description of a part (02b, 29a): its summary, the text of its entry in a description file, and the texts of the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-model`](../ikarita-model.md) › module `ikarita-model::description`

# module `ikarita-model::description`

- Kind: module
- Code: [`crates/model/src/description.rs`](../../../../crates/model/src/description.rs)

## What it does

> The description of a part (02b, 29a): its summary, the text of its entry in a description file, and the texts of the code.

## Entry points and pages

None.

## Uses

- [module `ikarita-model::map`](map.md) · approximate · `use` line · [`crates/model/src/description.rs:5`](../../../../crates/model/src/description.rs#L5)

Indirect: 4 more parts, through the parts above.

## Used by

- [module `ikarita-model::boundary`](boundary.md) · approximate · `use` line · [`crates/model/src/boundary.rs:17`](../../../../crates/model/src/boundary.rs#L17)
- [module `ikarita-model::check`](check.md) · approximate · 1 relation of a part inside · [`crates/model/src/check/part.rs:7`](../../../../crates/model/src/check/part.rs#L7)
- [module `ikarita-model::map`](map.md) · approximate · `use` line · [`crates/model/src/map.rs:10`](../../../../crates/model/src/map.rs#L10)

Indirect: 11 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__boundary["module boundary"]
  crate__ikarita_model__check["module check"]
  crate__ikarita_model__description["module description"]:::this
  crate__ikarita_model__map["module map"]
  crate__ikarita_model__boundary -.-> crate__ikarita_model__description
  crate__ikarita_model__check -.-> crate__ikarita_model__description
  crate__ikarita_model__description -.-> crate__ikarita_model__map
  crate__ikarita_model__map -.-> crate__ikarita_model__description
  classDef this stroke-width:3px
```
