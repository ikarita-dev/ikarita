---
type: Part
title: "module ikarita-core::request::libraries"
description: "The lines from a library of the repository to a service or a store that the App names and that no box of the App calls (33a, D975): the box had no line, and the library beside it did the work."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::request`](../request.md) › module `ikarita-core::request::libraries`

# module `ikarita-core::request::libraries`

- Kind: module
- Code: [`crates/core/src/request/libraries.rs`](../../../../../crates/core/src/request/libraries.rs)

## What it does

> The lines from a library of the repository to a service or a store that
> the App names and that no box of the App calls (33a, D975): the box had
> no line, and the library beside it did the work.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/request/libraries.rs:7`](../../../../../crates/core/src/request/libraries.rs#L7)
- [module `ikarita-core::levels`](../levels.md) · approximate · `use` line · [`crates/core/src/request/libraries.rs:13`](../../../../../crates/core/src/request/libraries.rs#L13)
- [module `ikarita-core::request::alone`](alone.md) · approximate · `use` line · [`crates/core/src/request/libraries.rs:10`](../../../../../crates/core/src/request/libraries.rs#L10)
- [module `ikarita-core::request::data`](data.md) · approximate · `use` line · [`crates/core/src/request/libraries.rs:11`](../../../../../crates/core/src/request/libraries.rs#L11)
- [module `ikarita-core::request::lines`](lines.md) · approximate · `use` line, path in the code · [`crates/core/src/request/libraries.rs:12`](../../../../../crates/core/src/request/libraries.rs#L12)

Indirect: 20 more parts, through the parts above.

## Used by

- [module `ikarita-core::request::level`](level.md) · approximate · `use` line, path in the code · [`crates/core/src/request/level.rs:15`](../../../../../crates/core/src/request/level.rs#L15)

Indirect: 15 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__request__alone["module alone"]
  crate__ikarita_core__request__data["module data"]
  crate__ikarita_core__request__level["module level"]
  crate__ikarita_core__request__libraries["module libraries"]:::this
  crate__ikarita_core__request__lines["module lines"]
  crate__ikarita_core__request__level -.-> crate__ikarita_core__request__libraries
  crate__ikarita_core__request__libraries -.-> crate__ikarita_model
  crate__ikarita_core__request__libraries -.-> crate__ikarita_core__levels
  crate__ikarita_core__request__libraries -.-> crate__ikarita_core__request__alone
  crate__ikarita_core__request__libraries -.-> crate__ikarita_core__request__data
  crate__ikarita_core__request__libraries -.-> crate__ikarita_core__request__lines
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
