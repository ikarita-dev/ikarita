---
type: Part
title: "module ikarita-core::pages::items"
description: "The items of \"Entry points and pages\" (D33, D43), made one time for the whole map."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::pages`](../pages.md) › module `ikarita-core::pages::items`

# module `ikarita-core::pages::items`

- Kind: module
- Code: [`crates/core/src/pages/items.rs`](../../../../../crates/core/src/pages/items.rs)

## What it does

> The items of "Entry points and pages" (D33, D43), made one time for
> the whole map. The page of a part lists the items of the part and of
> each part inside it, so one item is on the page of its part and on the
> page of each part above it. The text of an item is the same on each of
> these pages; only its links change. Each page adds only the links.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/pages/items.rs:9`](../../../../../crates/core/src/pages/items.rs#L9)
- [module `ikarita-core::pages::text`](text.md) · approximate · `use` line · [`crates/core/src/pages/items.rs:11`](../../../../../crates/core/src/pages/items.rs#L11)
- [module `ikarita-core::pages::words`](words.md) · approximate · `use` line · [`crates/core/src/pages/items.rs:12`](../../../../../crates/core/src/pages/items.rs#L12)

Indirect: 2 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__pages__items["module items"]:::this
  crate__ikarita_core__pages__text["module text"]
  crate__ikarita_core__pages__words["module words"]
  crate__ikarita_core__pages__items -.-> crate__ikarita_model
  crate__ikarita_core__pages__items -.-> crate__ikarita_core__pages__text
  crate__ikarita_core__pages__items -.-> crate__ikarita_core__pages__words
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
