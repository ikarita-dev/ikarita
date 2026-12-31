---
type: Part
title: "module ikarita-core::request::inside::jobs"
description: "The schedules and the queue consumers that start work in an open folder (33i): they ask it, so they are at the left, below the request."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::inside`](../inside.md) › module `ikarita-core::request::inside::jobs`

# module `ikarita-core::request::inside::jobs`

- Kind: module
- Code: [`crates/core/src/request/inside/jobs.rs`](../../../../../../crates/core/src/request/inside/jobs.rs)

## What it does

> The schedules and the queue consumers that start work in an open folder
> (33i): they ask it, so they are at the left, below the request. Many of
> one kind are the rows of one frame, with one line to the folder.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/request/inside/jobs.rs:7`](../../../../../../crates/core/src/request/inside/jobs.rs#L7)
- [module `ikarita-core::request::inside::files`](files.md) · approximate · `use` line · [`crates/core/src/request/inside/jobs.rs:9`](../../../../../../crates/core/src/request/inside/jobs.rs#L9)
- [module `ikarita-core::request::inside::lines`](lines.md) · approximate · `use` line · [`crates/core/src/request/inside/jobs.rs:10`](../../../../../../crates/core/src/request/inside/jobs.rs#L10)
- [module `ikarita-core::request::numbers`](../numbers.md) · approximate · `use` line · [`crates/core/src/request/inside/jobs.rs:12`](../../../../../../crates/core/src/request/inside/jobs.rs#L12)

Indirect: 20 more parts, through the parts above.

## Used by

- [module `ikarita-core::request::inside::layout`](layout.md) · approximate · `use` line · [`crates/core/src/request/inside/layout.rs:9`](../../../../../../crates/core/src/request/inside/layout.rs#L9)

Indirect: 20 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__request__inside__files["module files"]
  crate__ikarita_core__request__inside__jobs["module jobs"]:::this
  crate__ikarita_core__request__inside__layout["module layout"]
  crate__ikarita_core__request__inside__lines["module lines"]
  crate__ikarita_core__request__numbers["module numbers"]:::outside
  crate__ikarita_core__request__inside__jobs -.-> crate__ikarita_model
  crate__ikarita_core__request__inside__jobs -.-> crate__ikarita_core__request__inside__files
  crate__ikarita_core__request__inside__jobs -.-> crate__ikarita_core__request__inside__lines
  crate__ikarita_core__request__inside__jobs -.-> crate__ikarita_core__request__numbers
  crate__ikarita_core__request__inside__layout -.-> crate__ikarita_core__request__inside__jobs
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
