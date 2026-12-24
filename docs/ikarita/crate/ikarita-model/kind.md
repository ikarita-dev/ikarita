---
type: Part
title: "module ikarita-model::kind"
description: "The kind of a part (02a, D32, D204): an open list."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-model`](../ikarita-model.md) › module `ikarita-model::kind`

# module `ikarita-model::kind`

- Kind: module
- Code: [`crates/model/src/kind.rs`](../../../../crates/model/src/kind.rs)

## What it does

> The kind of a part (02a, D32, D204): an open list. A reader declares
> its kinds, each with its role, its form and the word of its language;
> the core and the views read the role, the form and the word, never the
> kind.

## Entry points and pages

None.

## Uses

- [module `ikarita-model::values`](values.md) · approximate · `use` line, path in the code · [`crates/model/src/kind.rs:11`](../../../../crates/model/src/kind.rs#L11)

## Used by

- [module `ikarita-model::boundary`](boundary.md) · approximate · `use` line, path in the code · [`crates/model/src/boundary.rs:20`](../../../../crates/model/src/boundary.rs#L20)
- [module `ikarita-model::folder_part`](folder_part.md) · approximate · `use` line, path in the code · [`crates/model/src/folder_part.rs:3`](../../../../crates/model/src/folder_part.rs#L3)
- [module `ikarita-model::map`](map.md) · approximate · `use` line · [`crates/model/src/map.rs:11`](../../../../crates/model/src/map.rs#L11)
- [module `ikarita-model::stable_name`](stable_name.md) · approximate · `use` line · [`crates/model/src/stable_name.rs:9`](../../../../crates/model/src/stable_name.rs#L9)

Indirect: 12 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__boundary["module boundary"]
  crate__ikarita_model__folder_Upart["module folder_part"]
  crate__ikarita_model__kind["module kind"]:::this
  crate__ikarita_model__map["module map"]
  crate__ikarita_model__stable_Uname["module stable_name"]
  crate__ikarita_model__values["module values"]
  crate__ikarita_model__boundary -.-> crate__ikarita_model__kind
  crate__ikarita_model__folder_Upart -.-> crate__ikarita_model__kind
  crate__ikarita_model__kind -.-> crate__ikarita_model__values
  crate__ikarita_model__map -.-> crate__ikarita_model__kind
  crate__ikarita_model__stable_Uname -.-> crate__ikarita_model__kind
  classDef this stroke-width:3px
```
