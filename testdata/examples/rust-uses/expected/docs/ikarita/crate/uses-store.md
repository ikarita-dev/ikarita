---
type: Part
title: "crate uses-store"
description: "The store, which the app names with a rename."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `uses-store`

# crate `uses-store`

- Kind: crate
- Output: library
- Code: [`crates/uses-store/src/lib.rs`](../../../crates/uses-store/src/lib.rs)

## What it does

> The store, which the app names with a rename.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [crate `uses-app`](uses-app.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/uses-app/Cargo.toml:9`](../../../crates/uses-app/Cargo.toml#L9)

## Neighbours

```mermaid
flowchart TB
  crate__uses_app("crate uses-app · library, binary")
  crate__uses_store("crate uses-store · library"):::this
  crate__uses_app --> crate__uses_store
  classDef this stroke-width:3px
```
