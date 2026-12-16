---
type: Part
title: "module ikarita-share-service::share"
description: "A stored share: its key in the bucket and its metadata (14b, \"The stored object\")."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-share-service`](../ikarita-share-service.md) › module `ikarita-share-service::share`

# module `ikarita-share-service::share`

- Kind: module
- Code: [`share-service/src/share.rs`](../../../../share-service/src/share.rs)

## What it does

> A stored share: its key in the bucket and its metadata (14b, "The
> stored object").

## Entry points and pages

None.

## Uses

- [crate `ikarita-share`](../ikarita-share.md) · approximate · 1 relation of a part inside · [`share-service/src/share.rs:4`](../../../../share-service/src/share.rs#L4)
- [module `ikarita-share-service::platform`](platform.md) · approximate · `use` line · [`share-service/src/share.rs:6`](../../../../share-service/src/share.rs#L6)
- [module `ikarita-share-service::time`](time.md) · approximate · `use` line · [`share-service/src/share.rs:7`](../../../../share-service/src/share.rs#L7)

## Used by

- [module `ikarita-share-service::api`](api.md) · approximate · `use` line, path in the code · [`share-service/src/api.rs:13`](../../../../share-service/src/api.rs#L13)
- [module `ikarita-share-service::pages`](pages.md) · approximate · `use` line, path in the code · [`share-service/src/pages.rs:11`](../../../../share-service/src/pages.rs#L11)
- [module `ikarita-share-service::sweep`](sweep.md) · approximate · `use` line · [`share-service/src/sweep.rs:6`](../../../../share-service/src/sweep.rs#L6)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_share("crate ikarita-share · library"):::outside
  crate__ikarita_share_service__api["module api"]
  crate__ikarita_share_service__pages["module pages"]
  crate__ikarita_share_service__platform["module platform"]
  crate__ikarita_share_service__share["module share"]:::this
  crate__ikarita_share_service__sweep["module sweep"]
  crate__ikarita_share_service__time["module time"]
  crate__ikarita_share_service__api -.-> crate__ikarita_share_service__share
  crate__ikarita_share_service__pages -.-> crate__ikarita_share_service__share
  crate__ikarita_share_service__share -.-> crate__ikarita_share
  crate__ikarita_share_service__share -.-> crate__ikarita_share_service__platform
  crate__ikarita_share_service__share -.-> crate__ikarita_share_service__time
  crate__ikarita_share_service__sweep -.-> crate__ikarita_share_service__share
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
