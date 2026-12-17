---
type: Part
title: "crate api"
description: "The API of the shop, on a Worker."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `api`

# crate `api`

- Kind: crate
- Output: Worker
- Code: [`crates/api/src/lib.rs`](../../../crates/api/src/lib.rs)
- Tags: `worker`

## What it does

The `description` in `Cargo.toml`: The API of the shop, on a Worker.

The doc comment:

> The API of the shop, on a Worker.

## Entry points and pages

- Worker `fetch` · [`crates/api/src/lib.rs:5`](../../../crates/api/src/lib.rs#L5)

## Uses

- [crate `agent-card`](agent-card.md) · exact · Cargo dependency, path in the code · [`crates/api/Cargo.toml:12`](../../../crates/api/Cargo.toml#L12)

## Used by

- [crate `cli`](cli.md) · approximate · address `shop.example.com` · [`crates/cli/src/main.rs:5`](../../../crates/cli/src/main.rs#L5)

## Neighbours

```mermaid
flowchart TB
  crate__agent_card("crate agent-card · library")
  crate__api("crate api · Worker"):::this
  crate__cli("crate cli · binary")
  crate__api --> crate__agent_card
  crate__cli -.-> crate__api
  classDef this stroke-width:3px
```
