---
type: Part
title: "crate catalog"
description: "Lists the items of the shop."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `catalog`

# crate `catalog`

- Kind: crate
- Output: library
- Code: [`crates/catalog/src/lib.rs`](../../../crates/catalog/src/lib.rs)

## What it does

> Lists the items of the shop.

## Entry points and pages

None.

## Uses

- [crate `pricing`](pricing.md) · exact · Cargo dependency · [`crates/catalog/Cargo.toml:8`](../../../crates/catalog/Cargo.toml#L8)

## Used by

- [crate `checkout`](checkout.md) · exact · Cargo dependency · [`crates/checkout/Cargo.toml:8`](../../../crates/checkout/Cargo.toml#L8)

## Neighbours

```mermaid
flowchart TB
  crate__catalog("crate catalog · library"):::this
  crate__checkout("crate checkout · library")
  crate__pricing("crate pricing · library")
  crate__catalog --> crate__pricing
  crate__checkout --> crate__catalog
  classDef this stroke-width:3px
```
