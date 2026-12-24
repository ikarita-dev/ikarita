---
type: Part
title: "crate guide"
description: "Holds the tips of the garden."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `guide`

# crate `guide`

- Kind: crate
- Output: library
- Code: [`crates/guide/src/lib.rs`](../../../crates/guide/src/lib.rs)

## What it does

The description file:

> Holds the tips of the garden.

Written by test/old on 2026-12-24, for commit 1fd0b72.

The doc comment:

> The guide of the gardener.

## Entry points and pages

None.

## Uses

None.

## Used by

- [crate `api`](api.md) · exact · Cargo dependency, path in the code · [`crates/api/Cargo.toml:10`](../../../crates/api/Cargo.toml#L10)

## Neighbours

```mermaid
flowchart TB
  crate__api("crate api · binary")
  crate__guide("crate guide · library"):::this
  crate__api --> crate__guide
  classDef this stroke-width:3px
```
