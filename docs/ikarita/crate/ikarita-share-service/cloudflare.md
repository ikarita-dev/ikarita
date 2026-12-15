---
type: Part
title: "module ikarita-share-service::cloudflare"
description: "The real platform: the bindings of `wrangler.toml` in the Workers runtime (14b, \"The parts of the service\"), and the request and the answer of the runtime."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-share-service`](../ikarita-share-service.md) › module `ikarita-share-service::cloudflare`

# module `ikarita-share-service::cloudflare`

- Kind: module
- Code: [`share-service/src/cloudflare.rs`](../../../../share-service/src/cloudflare.rs)

## What it does

> The real platform: the bindings of `wrangler.toml` in the Workers
> runtime (14b, "The parts of the service"), and the request and the
> answer of the runtime.

## Entry points and pages

None.

## Uses

- [module `ikarita-share-service::answer`](answer.md) · approximate · `use` line · [`share-service/src/cloudflare.rs:9`](../../../../share-service/src/cloudflare.rs#L9)
- [module `ikarita-share-service::platform`](platform.md) · approximate · `use` line · [`share-service/src/cloudflare.rs:10`](../../../../share-service/src/cloudflare.rs#L10)
- [R2 bucket `ikarita-shares`](../../data-store/r2-ikarita-shares.md) · exact · binding `SHARES` · [`share-service/src/cloudflare.rs:26`](../../../../share-service/src/cloudflare.rs#L26)

Indirect: 1 more part, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_share_service__answer["module answer"]
  crate__ikarita_share_service__cloudflare["module cloudflare"]:::this
  crate__ikarita_share_service__platform["module platform"]
  data_store__r2_ikarita_shares[("R2 bucket ikarita-shares")]:::outside
  crate__ikarita_share_service__cloudflare -.-> crate__ikarita_share_service__answer
  crate__ikarita_share_service__cloudflare -.-> crate__ikarita_share_service__platform
  crate__ikarita_share_service__cloudflare --> data_store__r2_ikarita_shares
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
