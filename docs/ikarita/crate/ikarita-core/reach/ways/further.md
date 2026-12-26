---
type: Part
title: "module ikarita-core::reach::ways::further"
description: "What a way says after its uses (35c): the code that it asks, its gaps, the nearest tables of a long list and the functions before a service."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::reach`](../../reach.md) › [module `ikarita-core::reach::ways`](../ways.md) › module `ikarita-core::reach::ways::further`

# module `ikarita-core::reach::ways::further`

- Kind: module
- Code: [`crates/core/src/reach/ways/further.rs`](../../../../../../crates/core/src/reach/ways/further.rs)

## What it does

> What a way says after its uses (35c): the code that it asks, its gaps, the nearest tables of a long list and the functions before a service.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/reach/ways/further.rs:5`](../../../../../../crates/core/src/reach/ways/further.rs#L5)
- [module `ikarita-core::reach::asks`](../asks.md) · approximate · `use` line · [`crates/core/src/reach/ways/further.rs:7`](../../../../../../crates/core/src/reach/ways/further.rs#L7)
- [module `ikarita-core::reach::ways::outside`](outside.md) · approximate · `use` line · [`crates/core/src/reach/ways/further.rs:9`](../../../../../../crates/core/src/reach/ways/further.rs#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__reach__asks["module asks"]:::outside
  crate__ikarita_core__reach__ways__further["module further"]:::this
  crate__ikarita_core__reach__ways__outside["module outside"]
  crate__ikarita_core__reach__ways__further -.-> crate__ikarita_model
  crate__ikarita_core__reach__ways__further -.-> crate__ikarita_core__reach__asks
  crate__ikarita_core__reach__ways__further -.-> crate__ikarita_core__reach__ways__outside
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
