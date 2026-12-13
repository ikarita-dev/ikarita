---
type: Part
title: "crate tool-4"
description: "Tool number 4 of the set."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `tool-4`

# crate `tool-4`

- Kind: crate
- Output: library
- Code: [`crates/tool-4/src/lib.rs`](../../../crates/tool-4/src/lib.rs)

## What it does

> Tool number 4 of the set.

## Entry points and pages

None.

## Uses

- [crate `core`](core.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/tool-4/Cargo.toml:8`](../../../crates/tool-4/Cargo.toml#L8)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__core("crate core · library")
  crate__tool_4("crate tool-4 · library"):::this
  crate__tool_4 --> crate__core
  classDef this stroke-width:3px
```
