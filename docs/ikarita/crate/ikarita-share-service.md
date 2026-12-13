---
type: Part
title: "crate ikarita-share-service"
description: "The share service: one Cloudflare Worker that stores and serves locked snapshots."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `ikarita-share-service`

# crate `ikarita-share-service`

- Kind: crate
- Output: library
- Code: [`share-service/src/lib.rs`](../../../share-service/src/lib.rs)

## What it does

The `description` in `Cargo.toml`: The share service: one Cloudflare Worker that stores and serves locked snapshots.

The doc comment:

> The share service: one Cloudflare Worker that stores and serves locked snapshots.

## Entry points and pages

None.

## Uses

- [crate `ikarita-share`](ikarita-share.md) · exact · Cargo dependency · [`share-service/Cargo.toml:14`](../../../share-service/Cargo.toml#L14)

Indirect: 1 more part, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_share("crate ikarita-share · library")
  crate__ikarita_share_service("crate ikarita-share-service · library"):::this
  crate__ikarita_share_service --> crate__ikarita_share
  classDef this stroke-width:3px
```
