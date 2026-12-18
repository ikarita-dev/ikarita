---
type: Part
title: "module ikarita-core::served"
description: "The join of the website that a Worker serves (19d, \"The join\"; D225): each fact `served-folder` of a reader has two paths, and the core finds the two parts by their folders."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::served`

# module `ikarita-core::served`

- Kind: module
- Code: [`crates/core/src/served.rs`](../../../../crates/core/src/served.rs)

## What it does

> The join of the website that a Worker serves (19d, "The join"; D225):
> each fact `served-folder` of a reader has two paths, and the core finds
> the two parts by their folders. The fact is exact, or approximate
> (`served-folder-above`) when the folder is not in the tree and the
> website above it contains another website.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/served.rs:9`](../../../../crates/core/src/served.rs#L9)
- [module `ikarita-core::calls`](calls.md) · approximate · `use` line, path in the code · [`crates/core/src/served.rs:11`](../../../../crates/core/src/served.rs#L11)
- [module `ikarita-core::merge`](merge.md) · approximate · `use` line · [`crates/core/src/served.rs:12`](../../../../crates/core/src/served.rs#L12)
- [module `ikarita-core::run`](run.md) · approximate · `use` line · [`crates/core/src/served.rs:13`](../../../../crates/core/src/served.rs#L13)

Indirect: 4 more parts, through the parts above.

## Used by

- [module `ikarita-core::addresses`](addresses.md) · approximate · `use` line, path in the code · [`crates/core/src/addresses.rs:15`](../../../../crates/core/src/addresses.rs#L15)
- [module `ikarita-core::build`](build.md) · approximate · `use` line · [`crates/core/src/build.rs:23`](../../../../crates/core/src/build.rs#L23)
- [module `ikarita-core::calls`](calls.md) · approximate · `use` line, path in the code · [`crates/core/src/calls.rs:13`](../../../../crates/core/src/calls.rs#L13)
- [module `ikarita-core::not_looked_for`](not_looked_for.md) · approximate · path in the code · [`crates/core/src/not_looked_for.rs:52`](../../../../crates/core/src/not_looked_for.rs#L52)
- [module `ikarita-core::runs`](runs.md) · approximate · `use` line, path in the code · [`crates/core/src/runs.rs:12`](../../../../crates/core/src/runs.rs#L12)

Indirect: 6 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__addresses["module addresses"]
  crate__ikarita_core__build["module build"]
  crate__ikarita_core__calls["module calls"]
  crate__ikarita_core__merge["module merge"]
  crate__ikarita_core__not_Ulooked_Ufor["module not_looked_for"]
  crate__ikarita_core__run["module run"]
  crate__ikarita_core__runs["module runs"]
  crate__ikarita_core__served["module served"]:::this
  crate__ikarita_core__addresses -.-> crate__ikarita_core__served
  crate__ikarita_core__build -.-> crate__ikarita_core__served
  crate__ikarita_core__calls -.-> crate__ikarita_core__served
  crate__ikarita_core__not_Ulooked_Ufor -.-> crate__ikarita_core__served
  crate__ikarita_core__runs -.-> crate__ikarita_core__served
  crate__ikarita_core__served -.-> crate__ikarita_model
  crate__ikarita_core__served -.-> crate__ikarita_core__calls
  crate__ikarita_core__served -.-> crate__ikarita_core__merge
  crate__ikarita_core__served -.-> crate__ikarita_core__run
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
