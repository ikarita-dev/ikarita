---
type: Part
title: "module ikarita-core::request::inside::used"
description: "What a folder outside of an open Go package gives it (33i): which of its files come first, and how many of them the package uses."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::inside`](../inside.md) › module `ikarita-core::request::inside::used`

# module `ikarita-core::request::inside::used`

- Kind: module
- Code: [`crates/core/src/request/inside/used.rs`](../../../../../../crates/core/src/request/inside/used.rs)

## What it does

> What a folder outside of an open Go package gives it (33i): which of its
> files come first, and how many of them the package uses.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/request/inside/used.rs:6`](../../../../../../crates/core/src/request/inside/used.rs#L6)
- [module `ikarita-core::request::inside::files`](files.md) · approximate · `use` line · [`crates/core/src/request/inside/used.rs:8`](../../../../../../crates/core/src/request/inside/used.rs#L8)
- [module `ikarita-core::request::numbers`](../numbers.md) · approximate · `use` line · [`crates/core/src/request/inside/used.rs:9`](../../../../../../crates/core/src/request/inside/used.rs#L9)

Indirect: 21 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__request__inside__files["module files"]
  crate__ikarita_core__request__inside__used["module used"]:::this
  crate__ikarita_core__request__numbers["module numbers"]:::outside
  crate__ikarita_core__request__inside__used -.-> crate__ikarita_model
  crate__ikarita_core__request__inside__used -.-> crate__ikarita_core__request__inside__files
  crate__ikarita_core__request__inside__used -.-> crate__ikarita_core__request__numbers
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
