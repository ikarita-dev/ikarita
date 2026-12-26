---
type: Part
title: "module ikarita-core::reach::ways"
description: "The way of each address (35a): the line of the routes, the function that answers, and the tables and the services that the code of this address can use, each with its place."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::reach`](../reach.md) › module `ikarita-core::reach::ways`

# module `ikarita-core::reach::ways`

- Kind: module
- Code: [`crates/core/src/reach/ways.rs`](../../../../../crates/core/src/reach/ways.rs)

## What it does

> The way of each address (35a): the line of the routes, the function that answers, and the tables and the services that the code of this address can use, each with its place.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`crates/core/src/reach/ways.rs:6`](../../../../../crates/core/src/reach/ways.rs#L6)
- [module `ikarita-core::reach::asks`](asks.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/core/src/reach/ways.rs:12`](../../../../../crates/core/src/reach/ways.rs#L12)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__reach__asks["module asks"]
  crate__ikarita_core__reach__ways["module ways"]:::this
  crate__ikarita_core__reach__ways -.-> crate__ikarita_model
  crate__ikarita_core__reach__ways -.-> crate__ikarita_core__reach__asks
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 2 related parts outside and 4 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__reach__asks["module asks"]:::outside
  subgraph crate__ikarita_core__reach__ways ["module ways"]
    crate__ikarita_core__reach__ways__further["module further"]
    crate__ikarita_core__reach__ways__outside["module outside"]
  end
  crate__ikarita_core__reach__ways__further -.-> crate__ikarita_model
  crate__ikarita_core__reach__ways__further -.-> crate__ikarita_core__reach__asks
  crate__ikarita_core__reach__ways__further -.-> crate__ikarita_core__reach__ways__outside
  crate__ikarita_core__reach__ways__outside -.-> crate__ikarita_model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-core::reach::ways::further`](ways/further.md) · What a way says after its uses (35c): the code that it asks, its gaps, the nearest tables of a long list and the functions before a service. · uses 3, used by 0

### Row 2

- [module `ikarita-core::reach::ways::outside`](ways/outside.md) · What the code uses outside the repository: the places of each service, and the parts that use one. · uses 1, used by 1
