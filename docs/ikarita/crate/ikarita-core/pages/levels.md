---
type: Part
title: "module ikarita-core::pages::levels"
description: "The picture of a level, its limit, and the list of its parts by row (09b, \"The limit of a picture\", \"The list of the parts by row\"): level 1 in the README, and the inside of a part."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::pages`](../pages.md) › module `ikarita-core::pages::levels`

# module `ikarita-core::pages::levels`

- Kind: module
- Code: [`crates/core/src/pages/levels.rs`](../../../../../crates/core/src/pages/levels.rs)

## What it does

> The picture of a level, its limit, and the list of its parts by row
> (09b, "The limit of a picture", "The list of the parts by row"): level
> 1 in the README, and the inside of a part.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/pages/levels.rs:7`](../../../../../crates/core/src/pages/levels.rs#L7)
- [module `ikarita-core::levels`](../levels.md) · approximate · `use` line, path in the code · [`crates/core/src/pages/levels.rs:14`](../../../../../crates/core/src/pages/levels.rs#L14)
- [module `ikarita-core::pages::mermaid`](mermaid.md) · approximate · `use` line, path in the code · [`crates/core/src/pages/levels.rs:10`](../../../../../crates/core/src/pages/levels.rs#L10)
- [module `ikarita-core::pages::words`](words.md) · approximate · `use` line · [`crates/core/src/pages/levels.rs:12`](../../../../../crates/core/src/pages/levels.rs#L12)
- [module `ikarita-core::places`](../places.md) · approximate · `use` line · [`crates/core/src/pages/levels.rs:15`](../../../../../crates/core/src/pages/levels.rs#L15)

Indirect: 3 more parts, through the parts above.

## Used by

- [module `ikarita-core::pages::part_page`](part_page.md) · approximate · `use` line · [`crates/core/src/pages/part_page.rs:9`](../../../../../crates/core/src/pages/part_page.rs#L9)
- [module `ikarita-core::pages::readme`](readme.md) · approximate · `use` line · [`crates/core/src/pages/readme.rs:7`](../../../../../crates/core/src/pages/readme.rs#L7)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__pages__levels["module levels"]:::this
  crate__ikarita_core__pages__mermaid["module mermaid"]
  crate__ikarita_core__pages__part_Upage["module part_page"]
  crate__ikarita_core__pages__readme["module readme"]
  crate__ikarita_core__pages__words["module words"]
  crate__ikarita_core__places["module places"]:::outside
  crate__ikarita_core__pages__levels -.-> crate__ikarita_model
  crate__ikarita_core__pages__levels -.-> crate__ikarita_core__levels
  crate__ikarita_core__pages__levels -.-> crate__ikarita_core__pages__mermaid
  crate__ikarita_core__pages__levels -.-> crate__ikarita_core__pages__words
  crate__ikarita_core__pages__levels -.-> crate__ikarita_core__places
  crate__ikarita_core__pages__part_Upage -.-> crate__ikarita_core__pages__levels
  crate__ikarita_core__pages__readme -.-> crate__ikarita_core__pages__levels
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
