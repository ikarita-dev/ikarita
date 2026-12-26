---
type: Part
title: "module ikarita-core::request::deeper"
description: "The pictures below an App with a request (33a, \"One level deeper\"): a folder outside the picture shows its complete path, and the lines to the settings show only with their box."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::request`](../request.md) › module `ikarita-core::request::deeper`

# module `ikarita-core::request::deeper`

- Kind: module
- Code: [`crates/core/src/request/deeper.rs`](../../../../../crates/core/src/request/deeper.rs)

## What it does

> The pictures below an App with a request (33a, "One level deeper"): a
> folder outside the picture shows its complete path, and the lines to the
> settings show only with their box.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/request/deeper.rs:7`](../../../../../crates/core/src/request/deeper.rs#L7)
- [module `ikarita-core::levels`](../levels.md) · approximate · `use` line · [`crates/core/src/request/deeper.rs:9`](../../../../../crates/core/src/request/deeper.rs#L9)
- [module `ikarita-core::places`](../places.md) · approximate · `use` line · [`crates/core/src/request/deeper.rs:10`](../../../../../crates/core/src/request/deeper.rs#L10)
- [module `ikarita-core::tree`](../tree.md) · approximate · `use` line · [`crates/core/src/request/deeper.rs:11`](../../../../../crates/core/src/request/deeper.rs#L11)

Indirect: 22 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__places["module places"]:::outside
  crate__ikarita_core__request__deeper["module deeper"]:::this
  crate__ikarita_core__tree["module tree"]:::outside
  crate__ikarita_core__request__deeper -.-> crate__ikarita_model
  crate__ikarita_core__request__deeper -.-> crate__ikarita_core__levels
  crate__ikarita_core__request__deeper -.-> crate__ikarita_core__places
  crate__ikarita_core__request__deeper -.-> crate__ikarita_core__tree
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
