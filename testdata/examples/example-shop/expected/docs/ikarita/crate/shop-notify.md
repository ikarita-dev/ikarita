---
type: Part
title: "crate shop-notify"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `shop-notify`

# crate `shop-notify`

- Kind: crate
- Output: library
- Code: [`crates/shop-notify/src/lib.rs`](../../../crates/shop-notify/src/lib.rs)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [crate `shop-core`](shop-core.md) · exact · Cargo dependency · [`crates/shop-notify/Cargo.toml:9`](../../../crates/shop-notify/Cargo.toml#L9)

## Used by

- [crate `shop-api`](shop-api.md) · exact · Cargo dependency, and 2 relations of parts inside · [`crates/shop-api/Cargo.toml:13`](../../../crates/shop-api/Cargo.toml#L13)

## Addresses to check

- `/orders`, `/orders/{id}/refund`

## Neighbours

```mermaid
flowchart TB
  crate__shop_api("crate shop-api · Worker")
  crate__shop_core("crate shop-core · library")
  crate__shop_notify("crate shop-notify · library"):::this
  crate__shop_api --> crate__shop_notify
  crate__shop_notify --> crate__shop_core
  classDef this stroke-width:3px
```
