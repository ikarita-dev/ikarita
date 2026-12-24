---
type: Part
title: "module ikarita-core::request::head"
description: "The head of the frame of an App with a request (33a, \"The head of the frame\"): how many folders are drawn, and the names of the others, so that a person knows that no folder is forgotten."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::request`](../request.md) › module `ikarita-core::request::head`

# module `ikarita-core::request::head`

- Kind: module
- Code: [`crates/core/src/request/head.rs`](../../../../../crates/core/src/request/head.rs)

## What it does

> The head of the frame of an App with a request (33a, "The head of the
> frame"): how many folders are drawn, and the names of the others, so
> that a person knows that no folder is forgotten.

## Entry points and pages

None.

## Uses

- [module `ikarita-core::levels`](../levels.md) · approximate · `use` line · [`crates/core/src/request/head.rs:8`](../../../../../crates/core/src/request/head.rs#L8)
- [module `ikarita-core::tree`](../tree.md) · approximate · `use` line · [`crates/core/src/request/head.rs:9`](../../../../../crates/core/src/request/head.rs#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__request__head["module head"]:::this
  crate__ikarita_core__tree["module tree"]:::outside
  crate__ikarita_core__request__head -.-> crate__ikarita_core__levels
  crate__ikarita_core__request__head -.-> crate__ikarita_core__tree
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
