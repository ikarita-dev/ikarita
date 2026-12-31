---
type: Part
title: "module ikarita-core::request::inside::by_file"
description: "The map with each file of a Go package as a part (33i, \"Go\")."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::inside`](../inside.md) › module `ikarita-core::request::inside::by_file`

# module `ikarita-core::request::inside::by_file`

- Kind: module
- Code: [`crates/core/src/request/inside/by_file.rs`](../../../../../../crates/core/src/request/inside/by_file.rs)

## What it does

> The map with each file of a Go package as a part (33i, "Go"). A package is
> one part, but the picture of an open folder has a row for each file. The
> map data keeps the packages: only the pictures use this map.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/request/inside/by_file.rs:7`](../../../../../../crates/core/src/request/inside/by_file.rs#L7)
- [module `ikarita-core::levels`](../../levels.md) · approximate · `use` line, path in the code · [`crates/core/src/request/inside/by_file.rs:10`](../../../../../../crates/core/src/request/inside/by_file.rs#L10)
- [module `ikarita-core::request::changed`](../changed.md) · approximate · `use` line · [`crates/core/src/request/inside/by_file.rs:11`](../../../../../../crates/core/src/request/inside/by_file.rs#L11)
- [module `ikarita-core::request::inside::package_tree`](package_tree.md) · approximate · `use` line, path in the code · [`crates/core/src/request/inside/by_file.rs:9`](../../../../../../crates/core/src/request/inside/by_file.rs#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__request__changed["module changed"]:::outside
  crate__ikarita_core__request__inside__by_Ufile["module by_file"]:::this
  crate__ikarita_core__request__inside__package_Utree["module package_tree"]
  crate__ikarita_core__request__inside__by_Ufile -.-> crate__ikarita_model
  crate__ikarita_core__request__inside__by_Ufile -.-> crate__ikarita_core__levels
  crate__ikarita_core__request__inside__by_Ufile -.-> crate__ikarita_core__request__changed
  crate__ikarita_core__request__inside__by_Ufile -.-> crate__ikarita_core__request__inside__package_Utree
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
