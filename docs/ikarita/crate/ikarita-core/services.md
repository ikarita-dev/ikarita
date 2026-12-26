---
type: Part
title: "module ikarita-core::services"
description: "The catalog join (21a, D278): the services and the databases from the `PackageFact`s of all readers, their relations `package` and their facts."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::services`

# module `ikarita-core::services`

- Kind: module
- Code: [`crates/core/src/services.rs`](../../../../crates/core/src/services.rs)

## What it does

> The catalog join (21a, D278): the services and the databases from the
> `PackageFact`s of all readers, their relations `package` and their
> facts. It has no rule for one reader: it knows only the ecosystems and
> the rows of the catalog.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/core/src/services.rs:9`](../../../../crates/core/src/services.rs#L9)
- [module `ikarita-core::addresses`](addresses.md) · approximate · path in the code · [`crates/core/src/services.rs:92`](../../../../crates/core/src/services.rs#L92)
- [module `ikarita-core::merge`](merge.md) · approximate · `use` line · [`crates/core/src/services.rs:13`](../../../../crates/core/src/services.rs#L13)
- [module `ikarita-core::run`](run.md) · approximate · `use` line · [`crates/core/src/services.rs:14`](../../../../crates/core/src/services.rs#L14)

Indirect: 27 more parts, through the parts above.

## Used by

- [module `ikarita-core::build`](build.md) · approximate · `use` line · [`crates/core/src/build.rs:29`](../../../../crates/core/src/build.rs#L29)
- [module `ikarita-core::pages`](pages.md) · approximate · 2 relations of parts inside · [`crates/core/src/pages/names.rs:219`](../../../../crates/core/src/pages/names.rs#L219)
- [module `ikarita-core::run`](run.md) · approximate · path in the code · [`crates/core/src/run.rs:104`](../../../../crates/core/src/run.rs#L104)

Indirect: 24 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__addresses["module addresses"]
  crate__ikarita_core__build["module build"]
  crate__ikarita_core__merge["module merge"]
  crate__ikarita_core__pages["module pages"]
  crate__ikarita_core__run["module run"]
  crate__ikarita_core__services["module services"]:::this
  crate__ikarita_core__build -.-> crate__ikarita_core__services
  crate__ikarita_core__pages -.-> crate__ikarita_core__services
  crate__ikarita_core__run -.-> crate__ikarita_core__services
  crate__ikarita_core__services -.-> crate__ikarita_model
  crate__ikarita_core__services -.-> crate__ikarita_core__addresses
  crate__ikarita_core__services -.-> crate__ikarita_core__merge
  crate__ikarita_core__services -.-> crate__ikarita_core__run
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
