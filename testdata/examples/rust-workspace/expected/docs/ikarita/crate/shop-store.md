---
type: Part
title: "crate shop-store"
description: "Keeps the orders of the shop."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `shop-store`

# crate `shop-store`

- Kind: crate
- Output: library
- Code: [`crates/shop-store/src/lib.rs`](../../../crates/shop-store/src/lib.rs)

## What it does

> Keeps the orders of the shop.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [crate `shop-api`](shop-api.md) · exact · Cargo dependency · [`crates/shop-api/Cargo.toml:8`](../../../crates/shop-api/Cargo.toml#L8)

## Neighbours

```mermaid
flowchart TB
  crate__shop_api("crate shop-api · library")
  crate__shop_store("crate shop-store · library"):::this
  crate__shop_api --> crate__shop_store
  classDef this stroke-width:3px
```
