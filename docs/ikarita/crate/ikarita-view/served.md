---
type: Part
title: "module ikarita-view::served"
description: "The edit of a description (29c; D526): its script and its style, which only the local server sends, next to the page."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-view`](../ikarita-view.md) › module `ikarita-view::served`

# module `ikarita-view::served`

- Kind: module
- Code: [`crates/view/src/served.rs`](../../../../crates/view/src/served.rs)

## What it does

> The edit of a description (29c; D526): its script and its style, which
> only the local server sends, next to the page. No delivery of the page
> holds them, so the limit of 180 000 bytes of each delivery stays (D336);
> the two files together have at most 24 000 bytes, with no minification.

## Entry points and pages

None.

## Uses

None.

## Used by

- [crate `ikarita`](../ikarita.md) · approximate · 2 relations of parts inside · [`src/commands/open/served.rs:70`](../../../../src/commands/open/served.rs#L70)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita("crate ikarita · library, binary"):::outside
  crate__ikarita_view__served["module served"]:::this
  crate__ikarita -.-> crate__ikarita_view__served
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
