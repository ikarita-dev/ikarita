---
type: Part
title: "crate cli"
description: "The command line of the shop."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `cli`

# crate `cli`

- Kind: crate
- Output: binary
- Code: [`crates/cli/src/main.rs`](../../../crates/cli/src/main.rs)
- Tags: `clap`

## What it does

The `description` in `Cargo.toml`: The command line of the shop.

The doc comment:

> The command line of the shop.

## Entry points and pages

- CLI `cli` · [`crates/cli/src/main.rs:8`](../../../crates/cli/src/main.rs#L8)

## Uses

- [crate `api`](api.md) · approximate · address `shop.example.com` · [`crates/cli/src/main.rs:5`](../../../crates/cli/src/main.rs#L5)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__api("crate api · Worker")
  crate__cli("crate cli · binary"):::this
  crate__cli -.-> crate__api
  classDef this stroke-width:3px
```
