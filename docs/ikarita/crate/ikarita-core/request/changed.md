---
type: Part
title: "module ikarita-core::request::changed"
description: "Shows a changed folder or file in the view Change when its frame is too full: it takes the place of one with no change, so a person sees each change and no other box moves."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::request`](../request.md) › module `ikarita-core::request::changed`

# module `ikarita-core::request::changed`

- Kind: module
- Code: [`crates/core/src/request/changed.rs`](../../../../../crates/core/src/request/changed.rs)

## What it does

The description file:

> Shows a changed folder or file in the view Change when its frame is too full: it takes the place of one with no change, so a person sees each change and no other box moves.

Written by claude-code/claude-opus-5-6 on 2026-12-25, for commit 2ea6a64. The code changed after this text.

The doc comment:

> Which items of a full frame the view Change shows (33a): a changed folder or file that `+N more` hides takes the place of one with no change.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/request/changed.rs:5`](../../../../../crates/core/src/request/changed.rs#L5)
- [module `ikarita-core::change`](../change.md) · approximate · `use` line · [`crates/core/src/request/changed.rs:8`](../../../../../crates/core/src/request/changed.rs#L8)

## Used by

- [module `ikarita-core::request::folders`](folders.md) · approximate · `use` line, path in the code · [`crates/core/src/request/folders.rs:7`](../../../../../crates/core/src/request/folders.rs#L7)
- [module `ikarita-core::request::inside`](inside.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`crates/core/src/request/inside.rs:9`](../../../../../crates/core/src/request/inside.rs#L9)
- [module `ikarita-core::request::items`](items.md) · approximate · `use` line, path in the code · [`crates/core/src/request/items.rs:9`](../../../../../crates/core/src/request/items.rs#L9)
- [module `ikarita-core::request::level`](level.md) · approximate · `use` line · [`crates/core/src/request/level.rs:9`](../../../../../crates/core/src/request/level.rs#L9)
- [module `ikarita-core::request::work`](work.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/core/src/request/work.rs:8`](../../../../../crates/core/src/request/work.rs#L8)

Indirect: 14 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__change["module change"]:::outside
  crate__ikarita_core__request__changed["module changed"]:::this
  crate__ikarita_core__request__folders["module folders"]
  crate__ikarita_core__request__inside["module inside"]
  crate__ikarita_core__request__items["module items"]
  crate__ikarita_core__request__level["module level"]
  crate__ikarita_core__request__work["module work"]
  crate__ikarita_core__request__changed -.-> crate__ikarita_model
  crate__ikarita_core__request__changed -.-> crate__ikarita_core__change
  crate__ikarita_core__request__folders -.-> crate__ikarita_core__request__changed
  crate__ikarita_core__request__inside -.-> crate__ikarita_core__request__changed
  crate__ikarita_core__request__items -.-> crate__ikarita_core__request__changed
  crate__ikarita_core__request__level -.-> crate__ikarita_core__request__changed
  crate__ikarita_core__request__work -.-> crate__ikarita_core__request__changed
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
