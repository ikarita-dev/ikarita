---
type: Part
title: "crate shop-legacy-export"
description: "Writes the orders in the format of the old shop."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `shop-legacy-export`

# crate `shop-legacy-export`

- Kind: crate
- Output: binary
- Code: [`crates/shop-legacy-export/src/main.rs`](../../../crates/shop-legacy-export/src/main.rs)
- Tags: `clap`

## What it does

> Writes the orders in the format of the old shop.

## Entry points and pages

- CLI `legacy-export` · [`crates/shop-legacy-export/src/main.rs:8`](../../../crates/shop-legacy-export/src/main.rs#L8)

## Uses

- [crate `shop-store`](shop-store.md) · exact · Cargo dependency · [`crates/shop-legacy-export/Cargo.toml:9`](../../../crates/shop-legacy-export/Cargo.toml#L9)

Indirect: 3 more parts, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__shop_legacy_export("crate shop-legacy-export · binary"):::this
  crate__shop_store("crate shop-store · library")
  crate__shop_legacy_export --> crate__shop_store
  classDef this stroke-width:3px
```
