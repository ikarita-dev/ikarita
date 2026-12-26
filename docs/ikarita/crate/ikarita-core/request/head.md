---
type: Part
title: "module ikarita-core::request::head"
description: "The top folders of a picture (33a, D759): each folder at the top of the App, or of the repository, has a box; one with no part gets a quiet box."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::request`](../request.md) › module `ikarita-core::request::head`

# module `ikarita-core::request::head`

- Kind: module
- Code: [`crates/core/src/request/head.rs`](../../../../../crates/core/src/request/head.rs)

## What it does

> The top folders of a picture (33a, D759): each folder at the top of the
> App, or of the repository, has a box; one with no part gets a quiet box.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/request/head.rs:4`](../../../../../crates/core/src/request/head.rs#L4)
- [module `ikarita-core::flow`](../flow.md) · approximate · `use` line, path in the code · [`crates/core/src/request/head.rs:6`](../../../../../crates/core/src/request/head.rs#L6)
- [module `ikarita-core::levels`](../levels.md) · approximate · `use` line, path in the code · [`crates/core/src/request/head.rs:7`](../../../../../crates/core/src/request/head.rs#L7)
- [module `ikarita-core::places`](../places.md) · approximate · `use` line · [`crates/core/src/request/head.rs:8`](../../../../../crates/core/src/request/head.rs#L8)
- [module `ikarita-core::tree`](../tree.md) · approximate · `use` line · [`crates/core/src/request/head.rs:9`](../../../../../crates/core/src/request/head.rs#L9)

Indirect: 21 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__flow["module flow"]:::outside
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__places["module places"]:::outside
  crate__ikarita_core__request__head["module head"]:::this
  crate__ikarita_core__tree["module tree"]:::outside
  crate__ikarita_core__request__head -.-> crate__ikarita_model
  crate__ikarita_core__request__head -.-> crate__ikarita_core__flow
  crate__ikarita_core__request__head -.-> crate__ikarita_core__levels
  crate__ikarita_core__request__head -.-> crate__ikarita_core__places
  crate__ikarita_core__request__head -.-> crate__ikarita_core__tree
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
