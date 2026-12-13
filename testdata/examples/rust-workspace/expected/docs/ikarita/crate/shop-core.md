---
type: Part
title: "crate shop-core"
description: "The core types of the shop."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `shop-core`

# crate `shop-core`

- Kind: crate
- Output: library
- Code: [`crates/shop-core/src/lib.rs`](../../../crates/shop-core/src/lib.rs)

## What it does

> The core types of the shop.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [crate `shop-api`](shop-api.md) · exact · Cargo dependency · [`crates/shop-api/Cargo.toml:7`](../../../crates/shop-api/Cargo.toml#L7)

## Neighbours

```mermaid
flowchart TB
  crate__shop_api("crate shop-api · library")
  crate__shop_core("crate shop-core · library"):::this
  crate__shop_api --> crate__shop_core
  classDef this stroke-width:3px
```
