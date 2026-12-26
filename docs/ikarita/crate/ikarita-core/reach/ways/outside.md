---
type: Part
title: "module ikarita-core::reach::ways::outside"
description: "What the code uses outside the repository: the places of each service, and the parts that use one."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::reach`](../../reach.md) › [module `ikarita-core::reach::ways`](../ways.md) › module `ikarita-core::reach::ways::outside`

# module `ikarita-core::reach::ways::outside`

- Kind: module
- Code: [`crates/core/src/reach/ways/outside.rs`](../../../../../../crates/core/src/reach/ways/outside.rs)

## What it does

> What the code uses outside the repository: the places of each service, and the parts that use one.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/reach/ways/outside.rs:5`](../../../../../../crates/core/src/reach/ways/outside.rs#L5)

## Used by

- [module `ikarita-core::reach::ways::further`](further.md) · approximate · `use` line · [`crates/core/src/reach/ways/further.rs:9`](../../../../../../crates/core/src/reach/ways/further.rs#L9)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__reach__ways__further["module further"]
  crate__ikarita_core__reach__ways__outside["module outside"]:::this
  crate__ikarita_core__reach__ways__further -.-> crate__ikarita_core__reach__ways__outside
  crate__ikarita_core__reach__ways__outside -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
