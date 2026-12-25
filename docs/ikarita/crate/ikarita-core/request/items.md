---
type: Part
title: "module ikarita-core::request::items"
description: "The frames and the boxes of the picture of an App (33a, \"Which folders are open\"): the folder of each station is open, and each part stays in its folder."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::request`](../request.md) › module `ikarita-core::request::items`

# module `ikarita-core::request::items`

- Kind: module
- Code: [`crates/core/src/request/items.rs`](../../../../../crates/core/src/request/items.rs)

## What it does

> The frames and the boxes of the picture of an App (33a, "Which folders
> are open"): the folder of each station is open, and each part stays in
> its folder.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/request/items.rs:7`](../../../../../crates/core/src/request/items.rs#L7)
- [module `ikarita-core::levels`](../levels.md) · approximate · `use` line · [`crates/core/src/request/items.rs:13`](../../../../../crates/core/src/request/items.rs#L13)
- [module `ikarita-core::request::changed`](changed.md) · approximate · `use` line, path in the code · [`crates/core/src/request/items.rs:9`](../../../../../crates/core/src/request/items.rs#L9)
- [module `ikarita-core::request::layout`](layout.md) · approximate · `use` line · [`crates/core/src/request/items.rs:10`](../../../../../crates/core/src/request/items.rs#L10)
- [module `ikarita-core::request::numbers`](numbers.md) · approximate · `use` line · [`crates/core/src/request/items.rs:11`](../../../../../crates/core/src/request/items.rs#L11)

Indirect: 15 more parts, through the parts above.

## Used by

- [module `ikarita-core::request::level`](level.md) · approximate · `use` line · [`crates/core/src/request/level.rs:10`](../../../../../crates/core/src/request/level.rs#L10)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__request__changed["module changed"]
  crate__ikarita_core__request__items["module items"]:::this
  crate__ikarita_core__request__layout["module layout"]
  crate__ikarita_core__request__level["module level"]
  crate__ikarita_core__request__numbers["module numbers"]
  crate__ikarita_core__request__items -.-> crate__ikarita_model
  crate__ikarita_core__request__items -.-> crate__ikarita_core__levels
  crate__ikarita_core__request__items -.-> crate__ikarita_core__request__changed
  crate__ikarita_core__request__items -.-> crate__ikarita_core__request__layout
  crate__ikarita_core__request__items -.-> crate__ikarita_core__request__numbers
  crate__ikarita_core__request__level -.-> crate__ikarita_core__request__items
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
