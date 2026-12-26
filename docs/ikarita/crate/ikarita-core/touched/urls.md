---
type: Part
title: "module ikarita-core::touched::urls"
description: "The URLs of a map by their numbers (33b): one URL is an App and a path, and its methods are together."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::touched`](../touched.md) › module `ikarita-core::touched::urls`

# module `ikarita-core::touched::urls`

- Kind: module
- Code: [`crates/core/src/touched/urls.rs`](../../../../../crates/core/src/touched/urls.rs)

## What it does

> The URLs of a map by their numbers (33b): one URL is an App and a path, and its methods are together.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/touched/urls.rs:5`](../../../../../crates/core/src/touched/urls.rs#L5)
- [module `ikarita-core::build`](../build.md) · approximate · `use` line · [`crates/core/src/touched/urls.rs:8`](../../../../../crates/core/src/touched/urls.rs#L8)
- [module `ikarita-core::differs`](../differs.md) · approximate · 1 relation of a part inside · [`crates/core/src/touched/urls.rs:9`](../../../../../crates/core/src/touched/urls.rs#L9)
- [module `ikarita-core::reach`](../reach.md) · approximate · `use` line · [`crates/core/src/touched/urls.rs:10`](../../../../../crates/core/src/touched/urls.rs#L10)
- [module `ikarita-core::request`](../request.md) · approximate · `use` line · [`crates/core/src/touched/urls.rs:11`](../../../../../crates/core/src/touched/urls.rs#L11)

## Used by

- [module `ikarita-core::touched::parts`](parts.md) · approximate · `use` line · [`crates/core/src/touched/parts.rs:8`](../../../../../crates/core/src/touched/parts.rs#L8)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__build["module build"]:::outside
  crate__ikarita_core__differs["module differs"]:::outside
  crate__ikarita_core__reach["module reach"]:::outside
  crate__ikarita_core__request["module request"]:::outside
  crate__ikarita_core__touched__parts["module parts"]
  crate__ikarita_core__touched__urls["module urls"]:::this
  crate__ikarita_core__touched__parts -.-> crate__ikarita_core__touched__urls
  crate__ikarita_core__touched__urls -.-> crate__ikarita_model
  crate__ikarita_core__touched__urls -.-> crate__ikarita_core__build
  crate__ikarita_core__touched__urls -.-> crate__ikarita_core__differs
  crate__ikarita_core__touched__urls -.-> crate__ikarita_core__reach
  crate__ikarita_core__touched__urls -.-> crate__ikarita_core__request
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
