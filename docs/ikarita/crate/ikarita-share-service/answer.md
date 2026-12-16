---
type: Part
title: "module ikarita-share-service::answer"
description: "The answers of the service and their headers (14e, \"The headers\"): the headers of each answer, the content policy, the `Cache-Control` of each route, and the JSON errors of the API (14b)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-share-service`](../ikarita-share-service.md) › module `ikarita-share-service::answer`

# module `ikarita-share-service::answer`

- Kind: module
- Code: [`share-service/src/answer.rs`](../../../../share-service/src/answer.rs)

## What it does

> The answers of the service and their headers (14e, "The headers"):
> the headers of each answer, the content policy, the `Cache-Control`
> of each route, and the JSON errors of the API (14b).

## Entry points and pages

None.

## Uses

- [crate `ikarita-share`](../ikarita-share.md) · approximate · 1 relation of a part inside · [`share-service/src/answer.rs:5`](../../../../share-service/src/answer.rs#L5)

## Used by

- [module `ikarita-share-service::api`](api.md) · approximate · `use` line, path in the code · [`share-service/src/api.rs:10`](../../../../share-service/src/api.rs#L10)
- [module `ikarita-share-service::cloudflare`](cloudflare.md) · approximate · `use` line · [`share-service/src/cloudflare.rs:9`](../../../../share-service/src/cloudflare.rs#L9)
- [module `ikarita-share-service::pages`](pages.md) · approximate · `use` line, path in the code · [`share-service/src/pages.rs:8`](../../../../share-service/src/pages.rs#L8)
- [module `ikarita-share-service::route`](route.md) · approximate · `use` line, path in the code · [`share-service/src/route.rs:7`](../../../../share-service/src/route.rs#L7)
- [module `ikarita-share-service::site`](site.md) · approximate · `use` line, path in the code · [`share-service/src/site.rs:7`](../../../../share-service/src/site.rs#L7)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_share("crate ikarita-share · library"):::outside
  crate__ikarita_share_service__answer["module answer"]:::this
  crate__ikarita_share_service__api["module api"]
  crate__ikarita_share_service__cloudflare["module cloudflare"]
  crate__ikarita_share_service__pages["module pages"]
  crate__ikarita_share_service__route["module route"]
  crate__ikarita_share_service__site["module site"]
  crate__ikarita_share_service__answer -.-> crate__ikarita_share
  crate__ikarita_share_service__api -.-> crate__ikarita_share_service__answer
  crate__ikarita_share_service__cloudflare -.-> crate__ikarita_share_service__answer
  crate__ikarita_share_service__pages -.-> crate__ikarita_share_service__answer
  crate__ikarita_share_service__route -.-> crate__ikarita_share_service__answer
  crate__ikarita_share_service__site -.-> crate__ikarita_share_service__answer
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
