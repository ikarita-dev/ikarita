---
type: Part
title: "crate tool-5"
description: "Tool number 5 of the set."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `tool-5`

# crate `tool-5`

- Kind: crate
- Output: library
- Code: [`crates/tool-5/src/lib.rs`](../../../crates/tool-5/src/lib.rs)

## What it does

> Tool number 5 of the set.

## Entry points and pages

None.

## Uses

- [crate `core`](core.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/tool-5/Cargo.toml:8`](../../../crates/tool-5/Cargo.toml#L8)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__core("crate core · library")
  crate__tool_5("crate tool-5 · library"):::this
  crate__tool_5 --> crate__core
  classDef this stroke-width:3px
```
