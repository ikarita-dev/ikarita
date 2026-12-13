---
type: Part
title: "crate shop-util"
description: "Small helpers that the API needs."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `shop-util`

# crate `shop-util`

- Kind: crate
- Output: library
- Code: [`libs/shop-util/src/lib.rs`](../../../libs/shop-util/src/lib.rs)

## What it does

> Small helpers that the API needs.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [crate `shop-api`](shop-api.md) · exact · Cargo dependency · [`crates/shop-api/Cargo.toml:9`](../../../crates/shop-api/Cargo.toml#L9)

## Neighbours

```mermaid
flowchart TB
  crate__shop_api("crate shop-api · library")
  crate__shop_util("crate shop-util · library"):::this
  crate__shop_api --> crate__shop_util
  classDef this stroke-width:3px
```
