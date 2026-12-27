---
type: Part
title: "module ikarita-core::request::router::find"
description: "Finds the route of one line between two boxes, and accepts a good route early for a quiet line."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::router`](../router.md) › module `ikarita-core::request::router::find`

# module `ikarita-core::request::router::find`

- Kind: module
- Code: [`crates/core/src/request/router/find.rs`](../../../../../../crates/core/src/request/router/find.rs)

## What it does

The description file:

> Finds the route of one line between two boxes, and accepts a good route early for a quiet line.

Written by claude-code/claude-opus-5-6 on 2026-12-28, for commit db30a81. The code changed after this text.

The doc comment:

> The search of one route on the grid (33b).

## Entry points and pages

None.

## Uses

- [module `ikarita-core::request::router::far`](far.md) · approximate · `use` line, path in the code · [`crates/core/src/request/router/find.rs:3`](../../../../../../crates/core/src/request/router/find.rs#L3)
- [module `ikarita-core::request::router::search`](search.md) · approximate · `use` line · [`crates/core/src/request/router/find.rs:4`](../../../../../../crates/core/src/request/router/find.rs#L4)
- [module `ikarita-core::request::shapes`](../shapes.md) · approximate · `use` line · [`crates/core/src/request/router/find.rs:9`](../../../../../../crates/core/src/request/router/find.rs#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__request__router__far["module far"]
  crate__ikarita_core__request__router__find["module find"]:::this
  crate__ikarita_core__request__router__search["module search"]
  crate__ikarita_core__request__shapes["module shapes"]:::outside
  crate__ikarita_core__request__router__find -.-> crate__ikarita_core__request__router__far
  crate__ikarita_core__request__router__find -.-> crate__ikarita_core__request__router__search
  crate__ikarita_core__request__router__find -.-> crate__ikarita_core__request__shapes
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
