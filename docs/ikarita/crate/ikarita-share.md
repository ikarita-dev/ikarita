---
type: Part
title: "crate ikarita-share"
description: "The share format: the API version 1 and the layout of the locked bytes, with the lock as an option."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `ikarita-share`

# crate `ikarita-share`

- Kind: crate
- Output: library
- Code: [`crates/share/src/lib.rs`](../../../crates/share/src/lib.rs)

## What it does

The `description` in `Cargo.toml`: The share format: the API version 1 and the layout of the locked bytes, with the lock as an option.

The doc comment:

> The share format: the API version 1 and the layout of the locked bytes, with the lock as an option.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](ikarita-model.md) · exact · Cargo dependency · [`crates/share/Cargo.toml:11`](../../../crates/share/Cargo.toml#L11)

## Used by

- [crate `ikarita`](ikarita.md) · exact · Cargo dependency · [`Cargo.toml:57`](../../../Cargo.toml#L57)
- [crate `ikarita-share-service`](ikarita-share-service.md) · exact · Cargo dependency · [`share-service/Cargo.toml:14`](../../../share-service/Cargo.toml#L14)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita("crate ikarita · library, binary")
  crate__ikarita_model("crate ikarita-model · library")
  crate__ikarita_share("crate ikarita-share · library"):::this
  crate__ikarita_share_service("crate ikarita-share-service · library")
  crate__ikarita --> crate__ikarita_share
  crate__ikarita_share --> crate__ikarita_model
  crate__ikarita_share_service --> crate__ikarita_share
  classDef this stroke-width:3px
```
