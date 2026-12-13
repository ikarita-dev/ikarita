---
type: Part
title: "crate tool-1"
description: "Tool number 1 of the set."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `tool-1`

# crate `tool-1`

- Kind: crate
- Output: library
- Code: [`crates/tool-1/src/lib.rs`](../../../crates/tool-1/src/lib.rs)

## What it does

> Tool number 1 of the set.

## Entry points and pages

None.

## Uses

- [crate `core`](core.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/tool-1/Cargo.toml:8`](../../../crates/tool-1/Cargo.toml#L8)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__core("crate core · library")
  crate__tool_1("crate tool-1 · library"):::this
  crate__tool_1 --> crate__core
  classDef this stroke-width:3px
```
