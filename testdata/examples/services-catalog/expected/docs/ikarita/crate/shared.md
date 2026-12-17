---
type: Part
title: "crate shared"
description: "The types that the API and the tools share."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `shared`

# crate `shared`

- Kind: crate
- Output: library
- Code: [`crates/shared/src/lib.rs`](../../../crates/shared/src/lib.rs)

## What it does

The `description` in `Cargo.toml`: The types that the API and the tools share.

The doc comment:

> The types that the API and the tools share.

## Entry points and pages

None.

## Uses

None.

## Used by

- [crate `api`](api.md) · exact · Cargo dependency, `use` line · [`crates/api/Cargo.toml:9`](../../../crates/api/Cargo.toml#L9)

## Neighbours

```mermaid
flowchart TB
  crate__api("crate api · library")
  crate__shared("crate shared · library"):::this
  crate__api --> crate__shared
  classDef this stroke-width:3px
```
