---
type: Part
title: "module ikarita-core::error"
description: "The errors that stop the core (03a, 07a)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::error`

# module `ikarita-core::error`

- Kind: module
- Code: [`crates/core/src/error.rs`](../../../../crates/core/src/error.rs)

## What it does

> The errors that stop the core (03a, 07a). Each stops the tool, and it
> writes no map, also no part of a map (D59). The messages are made by
> the binary (10d).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/error.rs:7`](../../../../crates/core/src/error.rs#L7)

## Used by

- [module `ikarita-core::build`](build.md) · approximate · `use` line, path in the code · [`crates/core/src/build.rs:15`](../../../../crates/core/src/build.rs#L15)
- [module `ikarita-core::check`](check.md) · approximate · `use` line · [`crates/core/src/check.rs:11`](../../../../crates/core/src/check.rs#L11)
- [module `ikarita-core::content`](content.md) · approximate · `use` line, path in the code · [`crates/core/src/content.rs:10`](../../../../crates/core/src/content.rs#L10)
- [module `ikarita-core::entries`](entries.md) · approximate · `use` line, path in the code · [`crates/core/src/entries.rs:10`](../../../../crates/core/src/entries.rs#L10)
- [module `ikarita-core::run`](run.md) · approximate · `use` line, path in the code · [`crates/core/src/run.rs:8`](../../../../crates/core/src/run.rs#L8)

Indirect: 20 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__build["module build"]
  crate__ikarita_core__check["module check"]
  crate__ikarita_core__content["module content"]
  crate__ikarita_core__entries["module entries"]
  crate__ikarita_core__error["module error"]:::this
  crate__ikarita_core__run["module run"]
  crate__ikarita_core__build -.-> crate__ikarita_core__error
  crate__ikarita_core__check -.-> crate__ikarita_core__error
  crate__ikarita_core__content -.-> crate__ikarita_core__error
  crate__ikarita_core__entries -.-> crate__ikarita_core__error
  crate__ikarita_core__error -.-> crate__ikarita_model
  crate__ikarita_core__run -.-> crate__ikarita_core__error
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
