---
type: Part
title: "module ikarita-core::places::of_request"
description: "The places that only the picture of a request has (33a): the rows of the frames, the words, the line of the request and the quiet text."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::places`](../places.md) › module `ikarita-core::places::of_request`

# module `ikarita-core::places::of_request`

- Kind: module
- Code: [`crates/core/src/places/of_request.rs`](../../../../../crates/core/src/places/of_request.rs)

## What it does

> The places that only the picture of a request has (33a): the rows of the
> frames, the words, the line of the request and the quiet text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/places/of_request.rs:4`](../../../../../crates/core/src/places/of_request.rs#L4)
- [module `ikarita-core::levels`](../levels.md) · approximate · `use` line · [`crates/core/src/places/of_request.rs:10`](../../../../../crates/core/src/places/of_request.rs#L10)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__places__of_Urequest["module of_request"]:::this
  crate__ikarita_core__places__of_Urequest -.-> crate__ikarita_model
  crate__ikarita_core__places__of_Urequest -.-> crate__ikarita_core__levels
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
