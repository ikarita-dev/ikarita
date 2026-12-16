---
type: Part
title: "module ikarita-share-service::cors"
description: "The answers to a local page (14b, \"A share from a local page\"; D193): the page that `open` writes is a file, so its browser sends `Origin: null`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-share-service`](../ikarita-share-service.md) › module `ikarita-share-service::cors`

# module `ikarita-share-service::cors`

- Kind: module
- Code: [`share-service/src/cors.rs`](../../../../share-service/src/cors.rs)

## What it does

> The answers to a local page (14b, "A share from a local page"; D193):
> the page that `open` writes is a file, so its browser sends
> `Origin: null`. Only the two write routes of the API answer it with
> `Access-Control-Allow-Origin: null`, and only when the variable
> `LOCAL_PAGES` is `on`. A read of a share never gets it.
>
> `Origin: null` is not a guard: a page of any site sends it from a
> sandboxed frame. The guards stay the size limit, the limits of
> requests and the expiry (14f, "A share from a page").

## Entry points and pages

None.

## Uses

- [crate `ikarita-share`](../ikarita-share.md) · approximate · 1 relation of a part inside · [`share-service/src/cors.rs:11`](../../../../share-service/src/cors.rs#L11)
- [module `ikarita-share-service::answer`](answer.md) · approximate · `use` line, path in the code · [`share-service/src/cors.rs:13`](../../../../share-service/src/cors.rs#L13)
- [module `ikarita-share-service::platform`](platform.md) · approximate · `use` line · [`share-service/src/cors.rs:14`](../../../../share-service/src/cors.rs#L14)

## Used by

- [module `ikarita-share-service::route`](route.md) · approximate · `use` line, path in the code · [`share-service/src/route.rs:9`](../../../../share-service/src/route.rs#L9)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_share("crate ikarita-share · library"):::outside
  crate__ikarita_share_service__answer["module answer"]
  crate__ikarita_share_service__cors["module cors"]:::this
  crate__ikarita_share_service__platform["module platform"]
  crate__ikarita_share_service__route["module route"]
  crate__ikarita_share_service__cors -.-> crate__ikarita_share
  crate__ikarita_share_service__cors -.-> crate__ikarita_share_service__answer
  crate__ikarita_share_service__cors -.-> crate__ikarita_share_service__platform
  crate__ikarita_share_service__route -.-> crate__ikarita_share_service__cors
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
