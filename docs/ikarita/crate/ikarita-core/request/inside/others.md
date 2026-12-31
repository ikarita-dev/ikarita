---
type: Part
title: "module ikarita-core::request::inside::others"
description: "The many packages of one folder that use the open one (33i, \"Go\"): the ones that use it the least are one box, the folder that holds them."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::inside`](../inside.md) › module `ikarita-core::request::inside::others`

# module `ikarita-core::request::inside::others`

- Kind: module
- Code: [`crates/core/src/request/inside/others.rs`](../../../../../../crates/core/src/request/inside/others.rs)

## What it does

> The many packages of one folder that use the open one (33i, "Go"): the
> ones that use it the least are one box, the folder that holds them.

## Entry points and pages

None.

## Uses

- [module `ikarita-core::request::inside::files`](files.md) · approximate · `use` line · [`crates/core/src/request/inside/others.rs:7`](../../../../../../crates/core/src/request/inside/others.rs#L7)
- [module `ikarita-core::request::inside::outside`](outside.md) · approximate · `use` line · [`crates/core/src/request/inside/others.rs:8`](../../../../../../crates/core/src/request/inside/others.rs#L8)
- [module `ikarita-core::request::numbers`](../numbers.md) · approximate · `use` line · [`crates/core/src/request/inside/others.rs:10`](../../../../../../crates/core/src/request/inside/others.rs#L10)

Indirect: 21 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__request__inside__files["module files"]
  crate__ikarita_core__request__inside__others["module others"]:::this
  crate__ikarita_core__request__inside__outside["module outside"]
  crate__ikarita_core__request__numbers["module numbers"]:::outside
  crate__ikarita_core__request__inside__others -.-> crate__ikarita_core__request__inside__files
  crate__ikarita_core__request__inside__others -.-> crate__ikarita_core__request__inside__outside
  crate__ikarita_core__request__inside__others -.-> crate__ikarita_core__request__numbers
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
