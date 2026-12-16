---
type: Part
title: "module ikarita-share-service::time"
description: "The dates of the service: RFC 3339 in UTC to the second (`2026-12-13T08:15:42Z`), with its own code (16d: the tool formats a date with its own code, and the service does the same)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-share-service`](../ikarita-share-service.md) › module `ikarita-share-service::time`

# module `ikarita-share-service::time`

- Kind: module
- Code: [`share-service/src/time.rs`](../../../../share-service/src/time.rs)

## What it does

> The dates of the service: RFC 3339 in UTC to the second
> (`2026-12-13T08:15:42Z`), with its own code (16d: the tool formats a
> date with its own code, and the service does the same).

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `ikarita-share-service::api`](api.md) · approximate · `use` line · [`share-service/src/api.rs:14`](../../../../share-service/src/api.rs#L14)
- [module `ikarita-share-service::share`](share.md) · approximate · `use` line · [`share-service/src/share.rs:7`](../../../../share-service/src/share.rs#L7)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_share_service__api["module api"]
  crate__ikarita_share_service__share["module share"]
  crate__ikarita_share_service__time["module time"]:::this
  crate__ikarita_share_service__api -.-> crate__ikarita_share_service__time
  crate__ikarita_share_service__share -.-> crate__ikarita_share_service__time
  classDef this stroke-width:3px
```
