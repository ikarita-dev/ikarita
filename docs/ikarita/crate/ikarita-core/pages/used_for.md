---
type: Part
title: "module ikarita-core::pages::used_for"
description: "`## Used for` of the page of an outside service, a web address and a data store (22d, D322): each part that uses it, grouped by the path of its parent, with its description and how the code reaches it."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::pages`](../pages.md) › module `ikarita-core::pages::used_for`

# module `ikarita-core::pages::used_for`

- Kind: module
- Code: [`crates/core/src/pages/used_for.rs`](../../../../../crates/core/src/pages/used_for.rs)

## What it does

> `## Used for` of the page of an outside service, a web address and a
> data store (22d, D322): each part that uses it, grouped by the path of
> its parent, with its description and how the code reaches it. The
> page lists each row; only the card folds the rows with no description
> (D325).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/pages/used_for.rs:9`](../../../../../crates/core/src/pages/used_for.rs#L9)
- [module `ikarita-core::pages::text`](text.md) · approximate · `use` line · [`crates/core/src/pages/used_for.rs:11`](../../../../../crates/core/src/pages/used_for.rs#L11)
- [module `ikarita-core::pages::words`](words.md) · approximate · `use` line · [`crates/core/src/pages/used_for.rs:12`](../../../../../crates/core/src/pages/used_for.rs#L12)

Indirect: 2 more parts, through the parts above.

## Used by

- [module `ikarita-core::pages::part_page`](part_page.md) · approximate · `use` line · [`crates/core/src/pages/part_page.rs:13`](../../../../../crates/core/src/pages/part_page.rs#L13)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__pages__part_Upage["module part_page"]
  crate__ikarita_core__pages__text["module text"]
  crate__ikarita_core__pages__used_Ufor["module used_for"]:::this
  crate__ikarita_core__pages__words["module words"]
  crate__ikarita_core__pages__part_Upage -.-> crate__ikarita_core__pages__used_Ufor
  crate__ikarita_core__pages__used_Ufor -.-> crate__ikarita_model
  crate__ikarita_core__pages__used_Ufor -.-> crate__ikarita_core__pages__text
  crate__ikarita_core__pages__used_Ufor -.-> crate__ikarita_core__pages__words
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
