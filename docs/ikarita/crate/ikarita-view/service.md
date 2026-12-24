---
type: Part
title: "module ikarita-view::service"
description: "The view of the share service (16a, \"The view\"; 14b, \"The views\"): four files at `/v/<version>/`, with no inline script and no inline style, so that the content policy of the service needs no hash (14e)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-view`](../ikarita-view.md) › module `ikarita-view::service`

# module `ikarita-view::service`

- Kind: module
- Code: [`crates/view/src/service.rs`](../../../../crates/view/src/service.rs)

## What it does

> The view of the share service (16a, "The view"; 14b, "The views"):
> four files at `/v/<version>/`, with no inline script and no inline
> style, so that the content policy of the service needs no hash (14e).
> The script is the one of the mode `shared` (D335).

## Entry points and pages

None.

## Uses

None.

## Used by

- [crate `xtask`](../xtask.md) · approximate · 2 relations of parts inside · [`xtask/src/site.rs:34`](../../../../xtask/src/site.rs#L34)

## Neighbours

```mermaid
flowchart TB
  crate__xtask("crate xtask · binary"):::outside
  crate__ikarita_view__service["module service"]:::this
  crate__xtask -.-> crate__ikarita_view__service
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
