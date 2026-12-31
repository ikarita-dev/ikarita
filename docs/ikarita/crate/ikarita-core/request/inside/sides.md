---
type: Part
title: "module ikarita-core::request::inside::sides"
description: "The height of the two sides of an open folder of a crate (33i): many folders beside it do not make the folder too small to read."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::inside`](../inside.md) › module `ikarita-core::request::inside::sides`

# module `ikarita-core::request::inside::sides`

- Kind: module
- Code: [`crates/core/src/request/inside/sides.rs`](../../../../../../crates/core/src/request/inside/sides.rs)

## What it does

> The height of the two sides of an open folder of a crate (33i): many
> folders beside it do not make the folder too small to read.

## Entry points and pages

None.

## Uses

- [module `ikarita-core::request::changed`](../changed.md) · approximate · `use` line, path in the code · [`crates/core/src/request/inside/sides.rs:8`](../../../../../../crates/core/src/request/inside/sides.rs#L8)
- [module `ikarita-core::request::inside::files`](files.md) · approximate · `use` line · [`crates/core/src/request/inside/sides.rs:5`](../../../../../../crates/core/src/request/inside/sides.rs#L5)
- [module `ikarita-core::request::inside::layout`](layout.md) · approximate · `use` line, path in the code · [`crates/core/src/request/inside/sides.rs:6`](../../../../../../crates/core/src/request/inside/sides.rs#L6)
- [module `ikarita-core::request::inside::outside`](outside.md) · approximate · `use` line · [`crates/core/src/request/inside/sides.rs:7`](../../../../../../crates/core/src/request/inside/sides.rs#L7)

Indirect: 20 more parts, through the parts above.

## Used by

- [module `ikarita-core::request::inside::layout`](layout.md) · approximate · `use` line · [`crates/core/src/request/inside/layout.rs:10`](../../../../../../crates/core/src/request/inside/layout.rs#L10)

Indirect: 20 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__request__changed["module changed"]:::outside
  crate__ikarita_core__request__inside__files["module files"]
  crate__ikarita_core__request__inside__layout["module layout"]
  crate__ikarita_core__request__inside__outside["module outside"]
  crate__ikarita_core__request__inside__sides["module sides"]:::this
  crate__ikarita_core__request__inside__layout -.-> crate__ikarita_core__request__inside__sides
  crate__ikarita_core__request__inside__sides -.-> crate__ikarita_core__request__changed
  crate__ikarita_core__request__inside__sides -.-> crate__ikarita_core__request__inside__files
  crate__ikarita_core__request__inside__sides -.-> crate__ikarita_core__request__inside__layout
  crate__ikarita_core__request__inside__sides -.-> crate__ikarita_core__request__inside__outside
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
