---
type: Part
title: "crate shop-cli"
description: "The command-line tool of the shop."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `shop-cli`

# crate `shop-cli`

- Kind: crate
- Output: binary
- Code: [`crates/shop-cli/src/main.rs`](../../../crates/shop-cli/src/main.rs)
- Tags: `clap`

## What it does

> The command-line tool of the shop.

## Entry points and pages

- CLI `shop export` · [`crates/shop-cli/src/main.rs:17`](../../../crates/shop-cli/src/main.rs#L17)
- CLI `shop import` · [`crates/shop-cli/src/main.rs:22`](../../../crates/shop-cli/src/main.rs#L22)

## Uses

- [crate `shop-core`](shop-core.md) · exact · Cargo dependency · [`crates/shop-cli/Cargo.toml:14`](../../../crates/shop-cli/Cargo.toml#L14)
- [crate `shop-store`](shop-store.md) · exact · Cargo dependency · [`crates/shop-cli/Cargo.toml:15`](../../../crates/shop-cli/Cargo.toml#L15)

Indirect: 2 more parts, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__shop_cli("crate shop-cli · binary"):::this
  crate__shop_core("crate shop-core · library")
  crate__shop_store("crate shop-store · library")
  crate__shop_cli --> crate__shop_core
  crate__shop_cli --> crate__shop_store
  classDef this stroke-width:3px
```
