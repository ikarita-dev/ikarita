---
type: Part
title: "module ikarita-core::pages::readme"
description: "The README page of the committed map (09c, \"The README page\", D101): level 1, what the map did not look for, and the parts with no description."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::pages`](../pages.md) › module `ikarita-core::pages::readme`

# module `ikarita-core::pages::readme`

- Kind: module
- Code: [`crates/core/src/pages/readme.rs`](../../../../../crates/core/src/pages/readme.rs)

## What it does

> The README page of the committed map (09c, "The README page", D101):
> level 1, what the map did not look for, and the parts with no
> description.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/pages/readme.rs:5`](../../../../../crates/core/src/pages/readme.rs#L5)
- [module `ikarita-core::pages::levels`](levels.md) · approximate · `use` line · [`crates/core/src/pages/readme.rs:7`](../../../../../crates/core/src/pages/readme.rs#L7)
- [module `ikarita-core::pages::request`](request.md) · approximate · `use` line · [`crates/core/src/pages/readme.rs:8`](../../../../../crates/core/src/pages/readme.rs#L8)
- [module `ikarita-core::pages::text`](text.md) · approximate · `use` line · [`crates/core/src/pages/readme.rs:9`](../../../../../crates/core/src/pages/readme.rs#L9)
- [module `ikarita-core::pages::to_check`](to_check.md) · approximate · `use` line · [`crates/core/src/pages/readme.rs:10`](../../../../../crates/core/src/pages/readme.rs#L10)

Indirect: 8 more parts, through the parts above.

## Used by

- [module `ikarita-core::pages::part_page`](part_page.md) · approximate · `use` line · [`crates/core/src/pages/part_page.rs:10`](../../../../../crates/core/src/pages/part_page.rs#L10)
- [module `ikarita-core::pages::relations`](relations.md) · approximate · `use` line · [`crates/core/src/pages/relations.rs:10`](../../../../../crates/core/src/pages/relations.rs#L10)
- [module `ikarita-core::pages::request`](request.md) · approximate · `use` line · [`crates/core/src/pages/request.rs:10`](../../../../../crates/core/src/pages/request.rs#L10)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__pages__levels["module levels"]
  crate__ikarita_core__pages__part_Upage["module part_page"]
  crate__ikarita_core__pages__readme["module readme"]:::this
  crate__ikarita_core__pages__relations["module relations"]
  crate__ikarita_core__pages__request["module request"]
  crate__ikarita_core__pages__text["module text"]
  crate__ikarita_core__pages__to_Ucheck["module to_check"]
  crate__ikarita_core__pages__part_Upage -.-> crate__ikarita_core__pages__readme
  crate__ikarita_core__pages__readme -.-> crate__ikarita_model
  crate__ikarita_core__pages__readme -.-> crate__ikarita_core__pages__levels
  crate__ikarita_core__pages__readme -.-> crate__ikarita_core__pages__request
  crate__ikarita_core__pages__readme -.-> crate__ikarita_core__pages__text
  crate__ikarita_core__pages__readme -.-> crate__ikarita_core__pages__to_Ucheck
  crate__ikarita_core__pages__relations -.-> crate__ikarita_core__pages__readme
  crate__ikarita_core__pages__request -.-> crate__ikarita_core__pages__readme
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
