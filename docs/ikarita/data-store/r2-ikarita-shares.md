---
type: Part
title: "R2 bucket ikarita-shares"
description: "R2 bucket: binding `SHARES`, bucket name `ikarita-shares`."
x-ikarita-format: "1"
---

[Map](../README.md) › R2 bucket `ikarita-shares`

# R2 bucket `ikarita-shares`

- Kind: R2 bucket
- Code: [`share-service/wrangler.toml:23`](../../../share-service/wrangler.toml#L23)

## Used for

`ikarita-share-service ›`

- [module `ikarita-share-service::cloudflare`](../crate/ikarita-share-service/cloudflare.md): The real platform: the bindings of `wrangler.toml` in the Workers runtime (14b, "The parts of the service"), and the request and the answer of the runtime. Binding `SHARES`.

## What it does

- Binding: `SHARES`
- Bucket name: `ikarita-shares`
- Environment: `test`
- Worker: `ikarita-share`
- Wrangler file: [`share-service/wrangler.toml`](../../../share-service/wrangler.toml)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [crate `ikarita-share-service`](../crate/ikarita-share-service.md) · exact · 1 relation of a part inside · [`share-service/src/cloudflare.rs:26`](../../../share-service/src/cloudflare.rs#L26)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_share_service("crate ikarita-share-service · Worker")
  data_store__r2_ikarita_shares[("R2 bucket ikarita-shares")]:::this
  crate__ikarita_share_service --> data_store__r2_ikarita_shares
  classDef this stroke-width:3px
```
