---
type: Part
title: "module ikarita-core::request::urls"
description: "The URLs of a map (33a): the number of each way in counts only the ones that its own files declare."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::request`](../request.md) › module `ikarita-core::request::urls`

# module `ikarita-core::request::urls`

- Kind: module
- Code: [`crates/core/src/request/urls.rs`](../../../../../crates/core/src/request/urls.rs)

## What it does

> The URLs of a map (33a): the number of each way in counts only the ones
> that its own files declare.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/request/urls.rs:6`](../../../../../crates/core/src/request/urls.rs#L6)
- [module `ikarita-core::run`](../run.md) · approximate · `use` line · [`crates/core/src/request/urls.rs:8`](../../../../../crates/core/src/request/urls.rs#L8)

## Used by

- [module `ikarita-core::request::folders`](folders.md) · approximate · `use` line · [`crates/core/src/request/folders.rs:10`](../../../../../crates/core/src/request/folders.rs#L10)
- [module `ikarita-core::request::numbers`](numbers.md) · approximate · `use` line · [`crates/core/src/request/numbers.rs:8`](../../../../../crates/core/src/request/numbers.rs#L8)

Indirect: 16 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__request__folders["module folders"]
  crate__ikarita_core__request__numbers["module numbers"]
  crate__ikarita_core__request__urls["module urls"]:::this
  crate__ikarita_core__run["module run"]:::outside
  crate__ikarita_core__request__folders -.-> crate__ikarita_core__request__urls
  crate__ikarita_core__request__numbers -.-> crate__ikarita_core__request__urls
  crate__ikarita_core__request__urls -.-> crate__ikarita_model
  crate__ikarita_core__request__urls -.-> crate__ikarita_core__run
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
