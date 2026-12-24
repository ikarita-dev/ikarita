---
type: Part
title: "module ikarita-core::content"
description: "The content of each part (07a, \"The content of a part\"): the hash of each of its files and of its span."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::content`

# module `ikarita-core::content`

- Kind: module
- Code: [`crates/core/src/content.rs`](../../../../crates/core/src/content.rs)

## What it does

> The content of each part (07a, "The content of a part"): the hash of
> each of its files and of its span. Each file is read one time; the
> work grows with the lines and the spans of a file, not with their
> square.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`crates/core/src/content.rs:8`](../../../../crates/core/src/content.rs#L8)
- [module `ikarita-core::error`](error.md) · approximate · `use` line, path in the code · [`crates/core/src/content.rs:10`](../../../../crates/core/src/content.rs#L10)
- [module `ikarita-core::hash`](hash.md) · approximate · `use` line, path in the code · [`crates/core/src/content.rs:11`](../../../../crates/core/src/content.rs#L11)
- [module `ikarita-core::source`](source.md) · approximate · `use` line · [`crates/core/src/content.rs:12`](../../../../crates/core/src/content.rs#L12)

## Used by

- [module `ikarita-core::build`](build.md) · approximate · `use` line · [`crates/core/src/build.rs:13`](../../../../crates/core/src/build.rs#L13)
- [module `ikarita-core::change`](change.md) · approximate · 1 relation of a part inside · [`crates/core/src/change/parts.rs:11`](../../../../crates/core/src/change/parts.rs#L11)

Indirect: 22 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__build["module build"]
  crate__ikarita_core__change["module change"]
  crate__ikarita_core__content["module content"]:::this
  crate__ikarita_core__error["module error"]
  crate__ikarita_core__hash["module hash"]
  crate__ikarita_core__source["module source"]
  crate__ikarita_core__build -.-> crate__ikarita_core__content
  crate__ikarita_core__change -.-> crate__ikarita_core__content
  crate__ikarita_core__content -.-> crate__ikarita_model
  crate__ikarita_core__content -.-> crate__ikarita_core__error
  crate__ikarita_core__content -.-> crate__ikarita_core__hash
  crate__ikarita_core__content -.-> crate__ikarita_core__source
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
