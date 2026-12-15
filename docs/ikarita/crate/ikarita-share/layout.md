---
type: Part
title: "module ikarita-share::layout"
description: "The layout of the locked bytes, version 1 (14d, \"The steps of the tool\", step 5):"
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-share`](../ikarita-share.md) › module `ikarita-share::layout`

# module `ikarita-share::layout`

- Kind: module
- Code: [`crates/share/src/layout.rs`](../../../../crates/share/src/layout.rs)

## What it does

> The layout of the locked bytes, version 1 (14d, "The steps of the
> tool", step 5):
>
> | Offset | Length | Content |
> | --- | --- | --- |
> | 0 | 4 | the magic and version `IKS1` |
> | 4 | 12 | the nonce |
> | 16 | n | the ciphertext |
> | 16 + n | 16 | the tag |

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `ikarita-share::lock`](lock.md) · approximate · `use` line · [`crates/share/src/lock.rs:17`](../../../../crates/share/src/lock.rs#L17)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_share__layout["module layout"]:::this
  crate__ikarita_share__lock["module lock"]
  crate__ikarita_share__lock -.-> crate__ikarita_share__layout
  classDef this stroke-width:3px
```
