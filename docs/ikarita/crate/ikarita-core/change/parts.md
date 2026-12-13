---
type: Part
title: "module ikarita-core::change::parts"
description: "The change of each part (07c, \"The change of a part\", \"The change of an entry point and of a page\", \"Description not updated\"; D34, D44, D53, D139)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::change`](../change.md) › module `ikarita-core::change::parts`

# module `ikarita-core::change::parts`

- Kind: module
- Code: [`crates/core/src/change/parts.rs`](../../../../../crates/core/src/change/parts.rs)

## What it does

> The change of each part (07c, "The change of a part", "The change of
> an entry point and of a page", "Description not updated"; D34, D44,
> D53, D139).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/change/parts.rs:7`](../../../../../crates/core/src/change/parts.rs#L7)
- [module `ikarita-core::build`](../build.md) · approximate · `use` line · [`crates/core/src/change/parts.rs:10`](../../../../../crates/core/src/change/parts.rs#L10)
- [module `ikarita-core::content`](../content.md) · approximate · `use` line · [`crates/core/src/change/parts.rs:11`](../../../../../crates/core/src/change/parts.rs#L11)
- [module `ikarita-core::levels`](../levels.md) · approximate · `use` line, path in the code · [`crates/core/src/change/parts.rs:12`](../../../../../crates/core/src/change/parts.rs#L12)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__build["module build"]:::outside
  crate__ikarita_core__change__parts["module parts"]:::this
  crate__ikarita_core__content["module content"]:::outside
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__change__parts -.-> crate__ikarita_model
  crate__ikarita_core__change__parts -.-> crate__ikarita_core__build
  crate__ikarita_core__change__parts -.-> crate__ikarita_core__content
  crate__ikarita_core__change__parts -.-> crate__ikarita_core__levels
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
