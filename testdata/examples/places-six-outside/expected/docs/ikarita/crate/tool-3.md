---
type: Part
title: "crate tool-3"
description: "Tool number 3 of the set."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `tool-3`

# crate `tool-3`

- Kind: crate
- Output: library
- Code: [`crates/tool-3/src/lib.rs`](../../../crates/tool-3/src/lib.rs)

## What it does

> Tool number 3 of the set.

## Entry points and pages

None.

## Uses

- [crate `core`](core.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/tool-3/Cargo.toml:8`](../../../crates/tool-3/Cargo.toml#L8)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__core("crate core · library")
  crate__tool_3("crate tool-3 · library"):::this
  crate__tool_3 --> crate__core
  classDef this stroke-width:3px
```
