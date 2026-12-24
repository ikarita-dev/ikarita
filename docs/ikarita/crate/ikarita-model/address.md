---
type: Part
title: "module ikarita-model::address"
description: "The addresses of the code (22a, D301, D302): what an address is, its host, the hosts that are never a service, and the facts of the readers that the core joins (the address join, the path join)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-model`](../ikarita-model.md) › module `ikarita-model::address`

# module `ikarita-model::address`

- Kind: module
- Code: [`crates/model/src/address.rs`](../../../../crates/model/src/address.rs)

## What it does

> The addresses of the code (22a, D301, D302): what an address is, its
> host, the hosts that are never a service, and the facts of the readers
> that the core joins (the address join, the path join). They are facts
> of the boundary, not keys of the map data.

## Entry points and pages

None.

## Uses

- [module `ikarita-model::map`](map.md) · approximate · `use` line · [`crates/model/src/address.rs:6`](../../../../crates/model/src/address.rs#L6)
- [module `ikarita-model::stable_name`](stable_name.md) · approximate · `use` line · [`crates/model/src/address.rs:7`](../../../../crates/model/src/address.rs#L7)

Indirect: 4 more parts, through the parts above.

## Used by

- [module `ikarita-model::boundary`](boundary.md) · approximate · `use` line · [`crates/model/src/boundary.rs:15`](../../../../crates/model/src/boundary.rs#L15)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__address["module address"]:::this
  crate__ikarita_model__boundary["module boundary"]
  crate__ikarita_model__map["module map"]
  crate__ikarita_model__stable_Uname["module stable_name"]
  crate__ikarita_model__address -.-> crate__ikarita_model__map
  crate__ikarita_model__address -.-> crate__ikarita_model__stable_Uname
  crate__ikarita_model__boundary -.-> crate__ikarita_model__address
  classDef this stroke-width:3px
```
