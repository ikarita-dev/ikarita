---
type: Part
title: "module ikarita-share-service::sender"
description: "The sender of a request, as the key of a rate limit (14b, \"The limit of requests\"), and the check of a delete token."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-share-service`](../ikarita-share-service.md) › module `ikarita-share-service::sender`

# module `ikarita-share-service::sender`

- Kind: module
- Code: [`share-service/src/sender.rs`](../../../../share-service/src/sender.rs)

## What it does

> The sender of a request, as the key of a rate limit (14b, "The limit
> of requests"), and the check of a delete token.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `ikarita-share-service::api`](api.md) · approximate · `use` line · [`share-service/src/api.rs:12`](../../../../share-service/src/api.rs#L12)
- [module `ikarita-share-service::pages`](pages.md) · approximate · `use` line · [`share-service/src/pages.rs:10`](../../../../share-service/src/pages.rs#L10)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_share_service__api["module api"]
  crate__ikarita_share_service__pages["module pages"]
  crate__ikarita_share_service__sender["module sender"]:::this
  crate__ikarita_share_service__api -.-> crate__ikarita_share_service__sender
  crate__ikarita_share_service__pages -.-> crate__ikarita_share_service__sender
  classDef this stroke-width:3px
```
