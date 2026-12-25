---
type: Part
title: "module ikarita-core::flow::pages"
description: "The folder of the pages with its rows, and the folder of the files for the browser (33c)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::flow`](../flow.md) › module `ikarita-core::flow::pages`

# module `ikarita-core::flow::pages`

- Kind: module
- Code: [`crates/core/src/flow/pages.rs`](../../../../../crates/core/src/flow/pages.rs)

## What it does

> The folder of the pages with its rows, and the folder of the files for the
> browser (33c).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/flow/pages.rs:7`](../../../../../crates/core/src/flow/pages.rs#L7)
- [module `ikarita-core::flow::texts`](texts.md) · approximate · `use` line · [`crates/core/src/flow/pages.rs:9`](../../../../../crates/core/src/flow/pages.rs#L9)
- [module `ikarita-core::folder_parts`](../folder_parts.md) · approximate · `use` line · [`crates/core/src/flow/pages.rs:11`](../../../../../crates/core/src/flow/pages.rs#L11)
- [module `ikarita-core::request`](../request.md) · approximate · `use` line · [`crates/core/src/flow/pages.rs:12`](../../../../../crates/core/src/flow/pages.rs#L12)

## Used by

- [module `ikarita-core::flow::facts`](facts.md) · approximate · `use` line · [`crates/core/src/flow/facts.rs:15`](../../../../../crates/core/src/flow/facts.rs#L15)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__flow__facts["module facts"]
  crate__ikarita_core__flow__pages["module pages"]:::this
  crate__ikarita_core__flow__texts["module texts"]
  crate__ikarita_core__folder_Uparts["module folder_parts"]:::outside
  crate__ikarita_core__request["module request"]:::outside
  crate__ikarita_core__flow__facts -.-> crate__ikarita_core__flow__pages
  crate__ikarita_core__flow__pages -.-> crate__ikarita_model
  crate__ikarita_core__flow__pages -.-> crate__ikarita_core__flow__texts
  crate__ikarita_core__flow__pages -.-> crate__ikarita_core__folder_Uparts
  crate__ikarita_core__flow__pages -.-> crate__ikarita_core__request
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
