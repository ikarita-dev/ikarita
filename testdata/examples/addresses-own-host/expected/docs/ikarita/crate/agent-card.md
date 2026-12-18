---
type: Part
title: "crate agent-card"
description: "The agent card of the shop."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `agent-card`

# crate `agent-card`

- Kind: crate
- Output: library
- Code: [`crates/agent-card/src/lib.rs`](../../../crates/agent-card/src/lib.rs)

## What it does

The `description` in `Cargo.toml`: The agent card of the shop.

The doc comment:

> The agent card of the shop.

## Entry points and pages

None.

## Uses

None.

## Used by

- [crate `api`](api.md) · exact · Cargo dependency, path in the code · [`crates/api/Cargo.toml:12`](../../../crates/api/Cargo.toml#L12)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__agent_card("crate agent-card · library"):::this
  crate__api("crate api · Worker")
  crate__api --> crate__agent_card
  classDef this stroke-width:3px
```
