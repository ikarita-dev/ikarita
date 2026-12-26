---
type: Part
title: "module ikarita-core::request::alone"
description: "Finds the services, databases and stores that an app uses with no call in the code, so that the picture of a request still shows each one."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::request`](../request.md) › module `ikarita-core::request::alone`

# module `ikarita-core::request::alone`

- Kind: module
- Code: [`crates/core/src/request/alone.rs`](../../../../../crates/core/src/request/alone.rs)

## What it does

The description file:

> Finds the services, databases and stores that an app uses with no call in the code, so that the picture of a request still shows each one. It also gives the words that name the file, for example package in Gemfile.

Written by claude-code/claude-opus-5-6 on 2026-12-26, for commit a5d986e.

The doc comment:

> The services and the stores that an App uses with no call that a reader
> found (33a, D898): each one still has its box in the picture.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/request/alone.rs:6`](../../../../../crates/core/src/request/alone.rs#L6)
- [module `ikarita-core::levels`](../levels.md) · approximate · `use` line · [`crates/core/src/request/alone.rs:10`](../../../../../crates/core/src/request/alone.rs#L10)
- [module `ikarita-core::request::data`](data.md) · approximate · `use` line · [`crates/core/src/request/alone.rs:9`](../../../../../crates/core/src/request/alone.rs#L9)

Indirect: 22 more parts, through the parts above.

## Used by

- [module `ikarita-core::request::data`](data.md) · approximate · `use` line, path in the code · [`crates/core/src/request/data.rs:11`](../../../../../crates/core/src/request/data.rs#L11)
- [module `ikarita-core::request::level`](level.md) · approximate · `use` line, path in the code · [`crates/core/src/request/level.rs:15`](../../../../../crates/core/src/request/level.rs#L15)
- [module `ikarita-core::request::libraries`](libraries.md) · approximate · `use` line · [`crates/core/src/request/libraries.rs:10`](../../../../../crates/core/src/request/libraries.rs#L10)
- [module `ikarita-core::request::lines`](lines.md) · approximate · `use` line · [`crates/core/src/request/lines.rs:9`](../../../../../crates/core/src/request/lines.rs#L9)

Indirect: 12 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__request__alone["module alone"]:::this
  crate__ikarita_core__request__data["module data"]
  crate__ikarita_core__request__level["module level"]
  crate__ikarita_core__request__libraries["module libraries"]
  crate__ikarita_core__request__lines["module lines"]
  crate__ikarita_core__request__alone -.-> crate__ikarita_model
  crate__ikarita_core__request__alone -.-> crate__ikarita_core__levels
  crate__ikarita_core__request__alone -.-> crate__ikarita_core__request__data
  crate__ikarita_core__request__data -.-> crate__ikarita_core__request__alone
  crate__ikarita_core__request__level -.-> crate__ikarita_core__request__alone
  crate__ikarita_core__request__libraries -.-> crate__ikarita_core__request__alone
  crate__ikarita_core__request__lines -.-> crate__ikarita_core__request__alone
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
