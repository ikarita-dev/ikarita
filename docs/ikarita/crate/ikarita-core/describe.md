---
type: Part
title: "module ikarita-core::describe"
description: "The descriptions (07a, \"The descriptions\"; 02b, D52, D117): the uniform text, and the description of a part from its `docComment` and its `manifestDescription`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::describe`

# module `ikarita-core::describe`

- Kind: module
- Code: [`crates/core/src/describe.rs`](../../../../crates/core/src/describe.rs)

## What it does

> The descriptions (07a, "The descriptions"; 02b, D52, D117): the
> uniform text, and the description of a part from its `docComment` and
> its `manifestDescription`.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`crates/core/src/describe.rs:5`](../../../../crates/core/src/describe.rs#L5)
- [module `ikarita-core::sentence`](sentence.md) · approximate · `use` line · [`crates/core/src/describe.rs:7`](../../../../crates/core/src/describe.rs#L7)

## Used by

- [module `ikarita-core::build`](build.md) · approximate · `use` line · [`crates/core/src/build.rs:14`](../../../../crates/core/src/build.rs#L14)
- [module `ikarita-core::entries`](entries.md) · approximate · `use` line · [`crates/core/src/entries.rs:12`](../../../../crates/core/src/entries.rs#L12)

Indirect: 27 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__build["module build"]
  crate__ikarita_core__describe["module describe"]:::this
  crate__ikarita_core__entries["module entries"]
  crate__ikarita_core__sentence["module sentence"]
  crate__ikarita_core__build -.-> crate__ikarita_core__describe
  crate__ikarita_core__describe -.-> crate__ikarita_model
  crate__ikarita_core__describe -.-> crate__ikarita_core__sentence
  crate__ikarita_core__entries -.-> crate__ikarita_core__describe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
