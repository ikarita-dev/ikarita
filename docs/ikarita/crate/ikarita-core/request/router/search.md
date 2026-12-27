---
type: Part
title: "module ikarita-core::request::router::search"
description: "Holds the memory and the queue of the route search, used again for each line of a picture."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::router`](../router.md) › module `ikarita-core::request::router::search`

# module `ikarita-core::request::router::search`

- Kind: module
- Code: [`crates/core/src/request/router/search.rs`](../../../../../../crates/core/src/request/router/search.rs)

## What it does

The description file:

> Holds the memory and the queue of the route search, used again for each line of a picture.

Written by claude-code/claude-opus-5-6 on 2026-12-28, for commit db30a81.

The doc comment:

> What the search of one route knows of each state (33b), and the states that
> it still has to look at, the least cost first. The next route uses the
> same memory: a picture has many lines, and each one looks at few states.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-core::request::router::find`](find.md) · approximate · `use` line · [`crates/core/src/request/router/find.rs:4`](../../../../../../crates/core/src/request/router/find.rs#L4)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__request__router__find["module find"]
  crate__ikarita_core__request__router__search["module search"]:::this
  crate__ikarita_core__request__router__find -.-> crate__ikarita_core__request__router__search
  classDef this stroke-width:3px
```
