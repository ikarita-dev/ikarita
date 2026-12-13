---
type: Part
title: "crate pricing"
description: "Gives the price of each item."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `pricing`

# crate `pricing`

- Kind: crate
- Output: library
- Code: [`crates/pricing/src/lib.rs`](../../../crates/pricing/src/lib.rs)

## What it does

> Gives the price of each item.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [crate `checkout`](checkout.md) · exact · Cargo dependency · [`crates/checkout/Cargo.toml:9`](../../../crates/checkout/Cargo.toml#L9)

## Neighbours

```mermaid
flowchart TB
  crate__checkout("crate checkout · library")
  crate__pricing("crate pricing · library"):::this
  crate__checkout --> crate__pricing
  classDef this stroke-width:3px
```
