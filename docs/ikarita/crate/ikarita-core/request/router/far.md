---
type: Part
title: "module ikarita-core::request::router::far"
description: "Tells the search of a line the least cost that is still left, so that it looks at fewer places."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::router`](../router.md) › module `ikarita-core::request::router::far`

# module `ikarita-core::request::router::far`

- Kind: module
- Code: [`crates/core/src/request/router/far.rs`](../../../../../../crates/core/src/request/router/far.rs)

## What it does

The description file:

> Tells the search of a line the least cost that is still left, so that it looks at fewer places.

Written by claude-code/claude-opus-5-6 on 2026-12-28, for commit db30a81.

The doc comment:

> The least cost that a route still has to its box (33b): with it, the search
> looks near that box first.

## Entry points and pages

None.

## Uses

- [module `ikarita-core::request::shapes`](../shapes.md) · approximate · `use` line · [`crates/core/src/request/router/far.rs:5`](../../../../../../crates/core/src/request/router/far.rs#L5)

## Used by

- [module `ikarita-core::request::router::find`](find.md) · approximate · `use` line, path in the code · [`crates/core/src/request/router/find.rs:3`](../../../../../../crates/core/src/request/router/find.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__request__router__far["module far"]:::this
  crate__ikarita_core__request__router__find["module find"]
  crate__ikarita_core__request__shapes["module shapes"]:::outside
  crate__ikarita_core__request__router__far -.-> crate__ikarita_core__request__shapes
  crate__ikarita_core__request__router__find -.-> crate__ikarita_core__request__router__far
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
