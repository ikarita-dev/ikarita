---
type: Part
title: "R2 bucket shop-files"
description: "R2 bucket: binding `FILES`, bucket name `shop-files`."
x-ikarita-format: "1"
---

[Map](../README.md) › R2 bucket `shop-files`

# R2 bucket `shop-files`

- Kind: R2 bucket
- Code: [`crates/shop-api/wrangler.toml:14`](../../../crates/shop-api/wrangler.toml#L14)

## What it does

- Binding: `FILES`
- Bucket name: `shop-files`
- Environment: `staging`
- Worker: `shop-api`
- Wrangler file: [`crates/shop-api/wrangler.toml`](../../../crates/shop-api/wrangler.toml)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [crate `shop-api`](../crate/shop-api.md) · exact · binding `FILES`, and 1 relation of a part inside · [`crates/shop-api/src/lib.rs:40`](../../../crates/shop-api/src/lib.rs#L40)
- [crate `shop-store`](../crate/shop-store.md) · exact · 1 relation of a part inside · [`crates/shop-store/src/lib.rs:15`](../../../crates/shop-store/src/lib.rs#L15)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__shop_api("crate shop-api · Worker")
  crate__shop_store("crate shop-store · library")
  data_store__r2_shop_files[("R2 bucket shop-files")]:::this
  crate__shop_api --> data_store__r2_shop_files
  crate__shop_store --> data_store__r2_shop_files
  classDef this stroke-width:3px
```
