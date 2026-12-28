---
type: Part
title: "module ikarita-core::levels::texts"
description: "The texts of the path row and of the head of a picture (20b, \"The path row\", \"The frame and its head\")."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::levels`](../levels.md) › module `ikarita-core::levels::texts`

# module `ikarita-core::levels::texts`

- Kind: module
- Code: [`crates/core/src/levels/texts.rs`](../../../../../crates/core/src/levels/texts.rs)

## What it does

> The texts of the path row and of the head of a picture (20b, "The path
> row", "The frame and its head"). The places use only their number of
> characters, so the picture is the same on each computer (D92).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/levels/texts.rs:7`](../../../../../crates/core/src/levels/texts.rs#L7)
- [module `ikarita-core::levels::folders`](folders.md) · approximate · `use` line · [`crates/core/src/levels/texts.rs:9`](../../../../../crates/core/src/levels/texts.rs#L9)
- [module `ikarita-core::request`](../request.md) · approximate · `use` line, path in the code · [`crates/core/src/levels/texts.rs:11`](../../../../../crates/core/src/levels/texts.rs#L11)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__levels__folders["module folders"]
  crate__ikarita_core__levels__texts["module texts"]:::this
  crate__ikarita_core__request["module request"]:::outside
  crate__ikarita_core__levels__texts -.-> crate__ikarita_model
  crate__ikarita_core__levels__texts -.-> crate__ikarita_core__levels__folders
  crate__ikarita_core__levels__texts -.-> crate__ikarita_core__request
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
