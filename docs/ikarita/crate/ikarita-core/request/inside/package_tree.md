---
type: Part
title: "module ikarita-core::request::inside::package_tree"
description: "The packages of a Go app in the tree of their folders (33i, \"Go\")."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::inside`](../inside.md) › module `ikarita-core::request::inside::package_tree`

# module `ikarita-core::request::inside::package_tree`

- Kind: module
- Code: [`crates/core/src/request/inside/package_tree.rs`](../../../../../../crates/core/src/request/inside/package_tree.rs)

## What it does

> The packages of a Go app in the tree of their folders (33i, "Go"). On the
> map they are all directly in the App; beside an open package, many of them
> are one box: the folder that holds them.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/request/inside/package_tree.rs:7`](../../../../../../crates/core/src/request/inside/package_tree.rs#L7)

## Used by

- [module `ikarita-core::request::inside::by_file`](by_file.md) · approximate · `use` line, path in the code · [`crates/core/src/request/inside/by_file.rs:9`](../../../../../../crates/core/src/request/inside/by_file.rs#L9)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__request__inside__by_Ufile["module by_file"]
  crate__ikarita_core__request__inside__package_Utree["module package_tree"]:::this
  crate__ikarita_core__request__inside__by_Ufile -.-> crate__ikarita_core__request__inside__package_Utree
  crate__ikarita_core__request__inside__package_Utree -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
