---
type: Part
title: "module ikarita-core::request::inside::crates"
description: "The other crates of a workspace beside an open folder (33i, \"Rust\"): each one is a row, and many of them are rows of the folder that holds them."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::inside`](../inside.md) › module `ikarita-core::request::inside::crates`

# module `ikarita-core::request::inside::crates`

- Kind: module
- Code: [`crates/core/src/request/inside/crates.rs`](../../../../../../crates/core/src/request/inside/crates.rs)

## What it does

> The other crates of a workspace beside an open folder (33i, "Rust"): each one is a row, and many of them are rows of the folder that holds them.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/request/inside/crates.rs:5`](../../../../../../crates/core/src/request/inside/crates.rs#L5)
- [module `ikarita-core::request::changed`](../changed.md) · approximate · `use` line · [`crates/core/src/request/inside/crates.rs:10`](../../../../../../crates/core/src/request/inside/crates.rs#L10)
- [module `ikarita-core::request::inside::files`](files.md) · approximate · `use` line · [`crates/core/src/request/inside/crates.rs:7`](../../../../../../crates/core/src/request/inside/crates.rs#L7)
- [module `ikarita-core::request::inside::outside`](outside.md) · approximate · `use` line · [`crates/core/src/request/inside/crates.rs:8`](../../../../../../crates/core/src/request/inside/crates.rs#L8)
- [module `ikarita-core::request::numbers`](../numbers.md) · approximate · `use` line · [`crates/core/src/request/inside/crates.rs:11`](../../../../../../crates/core/src/request/inside/crates.rs#L11)

Indirect: 18 more parts, through the parts above.

## Used by

- [module `ikarita-core::request::inside::outside`](outside.md) · approximate · `use` line, path in the code · [`crates/core/src/request/inside/outside.rs:9`](../../../../../../crates/core/src/request/inside/outside.rs#L9)

Indirect: 17 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__request__changed["module changed"]:::outside
  crate__ikarita_core__request__inside__crates["module crates"]:::this
  crate__ikarita_core__request__inside__files["module files"]
  crate__ikarita_core__request__inside__outside["module outside"]
  crate__ikarita_core__request__numbers["module numbers"]:::outside
  crate__ikarita_core__request__inside__crates -.-> crate__ikarita_model
  crate__ikarita_core__request__inside__crates -.-> crate__ikarita_core__request__changed
  crate__ikarita_core__request__inside__crates -.-> crate__ikarita_core__request__inside__files
  crate__ikarita_core__request__inside__crates -.-> crate__ikarita_core__request__inside__outside
  crate__ikarita_core__request__inside__crates -.-> crate__ikarita_core__request__numbers
  crate__ikarita_core__request__inside__outside -.-> crate__ikarita_core__request__inside__crates
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
