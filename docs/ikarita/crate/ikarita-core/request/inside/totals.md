---
type: Part
title: "module ikarita-core::request::inside::totals"
description: "The numbers in the head of an open folder (33i): its URLs and its tables."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::inside`](../inside.md) › module `ikarita-core::request::inside::totals`

# module `ikarita-core::request::inside::totals`

- Kind: module
- Code: [`crates/core/src/request/inside/totals.rs`](../../../../../../crates/core/src/request/inside/totals.rs)

## What it does

> The numbers in the head of an open folder (33i): its URLs and its tables.

## Entry points and pages

None.

## Uses

- [module `ikarita-core::levels`](../../levels.md) · approximate · `use` line, path in the code · [`crates/core/src/request/inside/totals.rs:7`](../../../../../../crates/core/src/request/inside/totals.rs#L7)
- [module `ikarita-core::request::folders`](../folders.md) · approximate · `use` line · [`crates/core/src/request/inside/totals.rs:8`](../../../../../../crates/core/src/request/inside/totals.rs#L8)
- [module `ikarita-core::request::inside::files`](files.md) · approximate · `use` line · [`crates/core/src/request/inside/totals.rs:6`](../../../../../../crates/core/src/request/inside/totals.rs#L6)
- [module `ikarita-core::request::numbers`](../numbers.md) · approximate · `use` line · [`crates/core/src/request/inside/totals.rs:9`](../../../../../../crates/core/src/request/inside/totals.rs#L9)
- [module `ikarita-core::request::outside`](../outside.md) · approximate · `use` line · [`crates/core/src/request/inside/totals.rs:10`](../../../../../../crates/core/src/request/inside/totals.rs#L10)

Indirect: 19 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__request__folders["module folders"]:::outside
  crate__ikarita_core__request__inside__files["module files"]
  crate__ikarita_core__request__inside__totals["module totals"]:::this
  crate__ikarita_core__request__numbers["module numbers"]:::outside
  crate__ikarita_core__request__outside["module outside"]:::outside
  crate__ikarita_core__request__inside__totals -.-> crate__ikarita_core__levels
  crate__ikarita_core__request__inside__totals -.-> crate__ikarita_core__request__folders
  crate__ikarita_core__request__inside__totals -.-> crate__ikarita_core__request__inside__files
  crate__ikarita_core__request__inside__totals -.-> crate__ikarita_core__request__numbers
  crate__ikarita_core__request__inside__totals -.-> crate__ikarita_core__request__outside
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
