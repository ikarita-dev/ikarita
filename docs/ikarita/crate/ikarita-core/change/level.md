---
type: Part
title: "module ikarita-core::change::level"
description: "The marks of the boxes and the lines of one level, \"may be affected\" and the counts (07c, D50, D51, D99)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::change`](../change.md) › module `ikarita-core::change::level`

# module `ikarita-core::change::level`

- Kind: module
- Code: [`crates/core/src/change/level.rs`](../../../../../crates/core/src/change/level.rs)

## What it does

> The marks of the boxes and the lines of one level, "may be affected"
> and the counts (07c, D50, D51, D99).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/change/level.rs:6`](../../../../../crates/core/src/change/level.rs#L6)
- [module `ikarita-core::flow`](../flow.md) · approximate · `use` line · [`crates/core/src/change/level.rs:9`](../../../../../crates/core/src/change/level.rs#L9)
- [module `ikarita-core::levels`](../levels.md) · approximate · `use` line · [`crates/core/src/change/level.rs:10`](../../../../../crates/core/src/change/level.rs#L10)
- [module `ikarita-core::request`](../request.md) · approximate · `use` line, path in the code · [`crates/core/src/change/level.rs:11`](../../../../../crates/core/src/change/level.rs#L11)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__change__level["module level"]:::this
  crate__ikarita_core__flow["module flow"]:::outside
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__request["module request"]:::outside
  crate__ikarita_core__change__level -.-> crate__ikarita_model
  crate__ikarita_core__change__level -.-> crate__ikarita_core__flow
  crate__ikarita_core__change__level -.-> crate__ikarita_core__levels
  crate__ikarita_core__change__level -.-> crate__ikarita_core__request
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
