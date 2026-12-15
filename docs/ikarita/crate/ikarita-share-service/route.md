---
type: Part
title: "module ikarita-share-service::route"
description: "The routes of the service (14b, \"The API, version 1\"), with no other route: each request goes through `answer`, which gives each header of the answer in one place (14e)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-share-service`](../ikarita-share-service.md) › module `ikarita-share-service::route`

# module `ikarita-share-service::route`

- Kind: module
- Code: [`share-service/src/route.rs`](../../../../share-service/src/route.rs)

## What it does

> The routes of the service (14b, "The API, version 1"), with no other
> route: each request goes through `answer`, which gives each header of
> the answer in one place (14e).

## Entry points and pages

None.

## Uses

- [crate `ikarita-share`](../ikarita-share.md) · approximate · 1 relation of a part inside · [`share-service/src/route.rs:5`](../../../../share-service/src/route.rs#L5)
- [module `ikarita-share-service::answer`](answer.md) · approximate · `use` line, path in the code · [`share-service/src/route.rs:7`](../../../../share-service/src/route.rs#L7)
- [module `ikarita-share-service::api`](api.md) · approximate · `use` line, path in the code · [`share-service/src/route.rs:9`](../../../../share-service/src/route.rs#L9)
- [module `ikarita-share-service::pages`](pages.md) · approximate · `use` line, path in the code · [`share-service/src/route.rs:9`](../../../../share-service/src/route.rs#L9)
- [module `ikarita-share-service::platform`](platform.md) · approximate · `use` line · [`share-service/src/route.rs:8`](../../../../share-service/src/route.rs#L8)

Indirect: 3 more parts, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_share("crate ikarita-share · library"):::outside
  crate__ikarita_share_service__answer["module answer"]
  crate__ikarita_share_service__api["module api"]
  crate__ikarita_share_service__pages["module pages"]
  crate__ikarita_share_service__platform["module platform"]
  crate__ikarita_share_service__route["module route"]:::this
  crate__ikarita_share_service__route -.-> crate__ikarita_share
  crate__ikarita_share_service__route -.-> crate__ikarita_share_service__answer
  crate__ikarita_share_service__route -.-> crate__ikarita_share_service__api
  crate__ikarita_share_service__route -.-> crate__ikarita_share_service__pages
  crate__ikarita_share_service__route -.-> crate__ikarita_share_service__platform
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
