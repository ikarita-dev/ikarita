---
type: Part
title: "module ikarita-core::addresses"
description: "The address join (22a, D304 to D308): each `AddressFact` of a reader goes to the Worker of an own host, to a service of the catalog, or to a web address, by the steps of 22a; the core makes the web address parts."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::addresses`

# module `ikarita-core::addresses`

- Kind: module
- Code: [`crates/core/src/addresses.rs`](../../../../crates/core/src/addresses.rs)

## What it does

> The address join (22a, D304 to D308): each `AddressFact` of a reader
> goes to the Worker of an own host, to a service of the catalog, or to a
> web address, by the steps of 22a; the core makes the web address parts.
> Each relation of an address has the fact `address` and is approximate.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/core/src/addresses.rs:9`](../../../../crates/core/src/addresses.rs#L9)
- [module `ikarita-core::merge`](merge.md) · approximate · `use` line · [`crates/core/src/addresses.rs:13`](../../../../crates/core/src/addresses.rs#L13)
- [module `ikarita-core::run`](run.md) · approximate · `use` line · [`crates/core/src/addresses.rs:14`](../../../../crates/core/src/addresses.rs#L14)
- [module `ikarita-core::served`](served.md) · approximate · `use` line, path in the code · [`crates/core/src/addresses.rs:15`](../../../../crates/core/src/addresses.rs#L15)

Indirect: 26 more parts, through the parts above.

## Used by

- [module `ikarita-core::build`](build.md) · approximate · `use` line · [`crates/core/src/build.rs:10`](../../../../crates/core/src/build.rs#L10)
- [module `ikarita-core::pages`](pages.md) · approximate · 2 relations of parts inside · [`crates/core/src/pages/names.rs:219`](../../../../crates/core/src/pages/names.rs#L219)
- [module `ikarita-core::request`](request.md) · approximate · 1 relation of a part inside · [`crates/core/src/request/level.rs:15`](../../../../crates/core/src/request/level.rs#L15)
- [module `ikarita-core::run`](run.md) · approximate · path in the code · [`crates/core/src/run.rs:105`](../../../../crates/core/src/run.rs#L105)
- [module `ikarita-core::services`](services.md) · approximate · path in the code · [`crates/core/src/services.rs:92`](../../../../crates/core/src/services.rs#L92)

Indirect: 19 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__addresses["module addresses"]:::this
  crate__ikarita_core__build["module build"]
  crate__ikarita_core__merge["module merge"]
  crate__ikarita_core__pages["module pages"]
  crate__ikarita_core__request["module request"]
  crate__ikarita_core__run["module run"]
  crate__ikarita_core__served["module served"]
  crate__ikarita_core__services["module services"]
  crate__ikarita_core__addresses -.-> crate__ikarita_model
  crate__ikarita_core__addresses -.-> crate__ikarita_core__merge
  crate__ikarita_core__addresses -.-> crate__ikarita_core__run
  crate__ikarita_core__addresses -.-> crate__ikarita_core__served
  crate__ikarita_core__build -.-> crate__ikarita_core__addresses
  crate__ikarita_core__pages -.-> crate__ikarita_core__addresses
  crate__ikarita_core__request -.-> crate__ikarita_core__addresses
  crate__ikarita_core__run -.-> crate__ikarita_core__addresses
  crate__ikarita_core__services -.-> crate__ikarita_core__addresses
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
