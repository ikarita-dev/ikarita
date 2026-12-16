---
type: Part
title: "module ikarita-share-service::platform"
description: "The seam between the rules of the service and the Workers runtime: the bucket `SHARES`, the three rate limiting bindings, the assets `ASSETS`, the random source and the log."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-share-service`](../ikarita-share-service.md) › module `ikarita-share-service::platform`

# module `ikarita-share-service::platform`

- Kind: module
- Code: [`share-service/src/platform.rs`](../../../../share-service/src/platform.rs)

## What it does

> The seam between the rules of the service and the Workers runtime: the
> bucket `SHARES`, the three rate limiting bindings, the assets `ASSETS`,
> the random source and the log. `cloudflare.rs` gives the real one; the
> unit tests give a stand-in that counts exactly and can fail.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `ikarita-share-service::api`](api.md) · approximate · `use` line, path in the code · [`share-service/src/api.rs:11`](../../../../share-service/src/api.rs#L11)
- [module `ikarita-share-service::cloudflare`](cloudflare.md) · approximate · `use` line · [`share-service/src/cloudflare.rs:10`](../../../../share-service/src/cloudflare.rs#L10)
- [module `ikarita-share-service::cors`](cors.md) · approximate · `use` line · [`share-service/src/cors.rs:14`](../../../../share-service/src/cors.rs#L14)
- [module `ikarita-share-service::pages`](pages.md) · approximate · `use` line, path in the code · [`share-service/src/pages.rs:9`](../../../../share-service/src/pages.rs#L9)
- [module `ikarita-share-service::route`](route.md) · approximate · `use` line · [`share-service/src/route.rs:8`](../../../../share-service/src/route.rs#L8)
- [module `ikarita-share-service::share`](share.md) · approximate · `use` line · [`share-service/src/share.rs:6`](../../../../share-service/src/share.rs#L6)
- [module `ikarita-share-service::site`](site.md) · approximate · `use` line · [`share-service/src/site.rs:9`](../../../../share-service/src/site.rs#L9)
- [module `ikarita-share-service::sweep`](sweep.md) · approximate · `use` line · [`share-service/src/sweep.rs:5`](../../../../share-service/src/sweep.rs#L5)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
