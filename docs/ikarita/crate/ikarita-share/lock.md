---
type: Part
title: "module ikarita-share::lock"
description: "The lock of a snapshot (14d): raw DEFLATE at the best level, then AES-256-GCM with a new key and a new nonce from the random source of the system, and the additional authenticated data `IKS1`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-share`](../ikarita-share.md) › module `ikarita-share::lock`

# module `ikarita-share::lock`

- Kind: module
- Code: [`crates/share/src/lock.rs`](../../../../crates/share/src/lock.rs)

## What it does

> The lock of a snapshot (14d): raw DEFLATE at the best level, then
> AES-256-GCM with a new key and a new nonce from the random source of
> the system, and the additional authenticated data `IKS1`. The key stays
> in memory, for the link only (D83, D85).

## Entry points and pages

None.

## Uses

- [module `ikarita-share::layout`](layout.md) · approximate · `use` line · [`crates/share/src/lock.rs:17`](../../../../crates/share/src/lock.rs#L17)

## Used by

- [crate `ikarita`](../ikarita.md) · approximate · 1 relation of a part inside · [`src/commands/share/send.rs:7`](../../../../src/commands/share/send.rs#L7)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita("crate ikarita · library, binary"):::outside
  crate__ikarita_share__layout["module layout"]
  crate__ikarita_share__lock["module lock"]:::this
  crate__ikarita -.-> crate__ikarita_share__lock
  crate__ikarita_share__lock -.-> crate__ikarita_share__layout
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
