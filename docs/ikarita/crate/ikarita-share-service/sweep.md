---
type: Part
title: "module ikarita-share-service::sweep"
description: "The scheduled handler (14b, \"Expiry\", guard 2): it lists `shares/` page by page and deletes each share whose `expires` is not after the time of the run, with at most 40 calls to the bucket in one run."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-share-service`](../ikarita-share-service.md) › module `ikarita-share-service::sweep`

# module `ikarita-share-service::sweep`

- Kind: module
- Code: [`share-service/src/sweep.rs`](../../../../share-service/src/sweep.rs)

## What it does

> The scheduled handler (14b, "Expiry", guard 2): it lists `shares/`
> page by page and deletes each share whose `expires` is not after the
> time of the run, with at most 40 calls to the bucket in one run.

## Entry points and pages

None.

## Uses

- [module `ikarita-share-service::platform`](platform.md) · approximate · `use` line · [`share-service/src/sweep.rs:5`](../../../../share-service/src/sweep.rs#L5)
- [module `ikarita-share-service::share`](share.md) · approximate · `use` line · [`share-service/src/sweep.rs:6`](../../../../share-service/src/sweep.rs#L6)

Indirect: 2 more parts, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_share_service__platform["module platform"]
  crate__ikarita_share_service__share["module share"]
  crate__ikarita_share_service__sweep["module sweep"]:::this
  crate__ikarita_share_service__sweep -.-> crate__ikarita_share_service__platform
  crate__ikarita_share_service__sweep -.-> crate__ikarita_share_service__share
  classDef this stroke-width:3px
```
