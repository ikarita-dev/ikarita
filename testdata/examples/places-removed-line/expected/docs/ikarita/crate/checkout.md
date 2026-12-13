---
type: Part
title: "crate checkout"
description: "Takes the payment of a basket."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `checkout`

# crate `checkout`

- Kind: crate
- Output: library
- Code: [`crates/checkout/src/lib.rs`](../../../crates/checkout/src/lib.rs)

## What it does

> Takes the payment of a basket.

## Entry points and pages

None.

## Uses

- [crate `catalog`](catalog.md) · exact · Cargo dependency · [`crates/checkout/Cargo.toml:8`](../../../crates/checkout/Cargo.toml#L8)
- [crate `pricing`](pricing.md) · exact · Cargo dependency · [`crates/checkout/Cargo.toml:9`](../../../crates/checkout/Cargo.toml#L9)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__catalog("crate catalog · library")
  crate__checkout("crate checkout · library"):::this
  crate__pricing("crate pricing · library")
  crate__checkout --> crate__catalog
  crate__checkout --> crate__pricing
  classDef this stroke-width:3px
```
