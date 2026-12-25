---
type: Part
title: "module ikarita-share-service::pages"
description: "The pages and the files of the service (14b, 14e): `GET /s/<id>`, the files of a view at `/v/<version>/<file>`, and the pages `not-found`, `no-page`, `stopped` and `service-error`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-share-service`](../ikarita-share-service.md) › module `ikarita-share-service::pages`

# module `ikarita-share-service::pages`

- Kind: module
- Code: [`share-service/src/pages.rs`](../../../../share-service/src/pages.rs)

## What it does

> The pages and the files of the service (14b, 14e): `GET /s/<id>`, the
> files of a view at `/v/<version>/<file>`, and the pages `not-found`,
> `no-page`, `stopped` and `service-error`. The pages and the files of the site are
> in `site.rs`.

## Entry points and pages

None.

## Uses

- [crate `ikarita-share`](../ikarita-share.md) · approximate · 1 relation of a part inside · [`share-service/src/pages.rs:6`](../../../../share-service/src/pages.rs#L6)
- [module `ikarita-share-service::answer`](answer.md) · approximate · `use` line, path in the code · [`share-service/src/pages.rs:8`](../../../../share-service/src/pages.rs#L8)
- [module `ikarita-share-service::platform`](platform.md) · approximate · `use` line, path in the code · [`share-service/src/pages.rs:9`](../../../../share-service/src/pages.rs#L9)
- [module `ikarita-share-service::sender`](sender.md) · approximate · `use` line · [`share-service/src/pages.rs:10`](../../../../share-service/src/pages.rs#L10)
- [module `ikarita-share-service::share`](share.md) · approximate · `use` line, path in the code · [`share-service/src/pages.rs:11`](../../../../share-service/src/pages.rs#L11)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-share-service::route`](route.md) · approximate · `use` line, path in the code · [`share-service/src/route.rs:9`](../../../../share-service/src/route.rs#L9)
- [module `ikarita-share-service::site`](site.md) · approximate · `use` line · [`share-service/src/site.rs:10`](../../../../share-service/src/site.rs#L10)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_share("crate ikarita-share · library"):::outside
  crate__ikarita_share_service__answer["module answer"]
  crate__ikarita_share_service__pages["module pages"]:::this
  crate__ikarita_share_service__platform["module platform"]
  crate__ikarita_share_service__route["module route"]
  crate__ikarita_share_service__sender["module sender"]
  crate__ikarita_share_service__share["module share"]
  crate__ikarita_share_service__site["module site"]
  crate__ikarita_share_service__pages -.-> crate__ikarita_share
  crate__ikarita_share_service__pages -.-> crate__ikarita_share_service__answer
  crate__ikarita_share_service__pages -.-> crate__ikarita_share_service__platform
  crate__ikarita_share_service__pages -.-> crate__ikarita_share_service__sender
  crate__ikarita_share_service__pages -.-> crate__ikarita_share_service__share
  crate__ikarita_share_service__route -.-> crate__ikarita_share_service__pages
  crate__ikarita_share_service__site -.-> crate__ikarita_share_service__pages
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
