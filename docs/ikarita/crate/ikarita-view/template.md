---
type: Part
title: "module ikarita-view::template"
description: "The template view (23a, 23b; D391) and the edit of a description (29c; D526): their scripts and their styles, which only the local server sends, next to the page."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-view`](../ikarita-view.md) › module `ikarita-view::template`

# module `ikarita-view::template`

- Kind: module
- Code: [`crates/view/src/template.rs`](../../../../crates/view/src/template.rs)

## What it does

> The template view (23a, 23b; D391) and the edit of a description
> (29c; D526): their scripts and their styles, which only the local
> server sends, next to the page. No delivery of the page holds them, so
> the limit of 180 000 bytes of each delivery stays (D336); each pair of
> a script and a style has its own limit of 24 000 bytes, with no
> minification.

## Entry points and pages

None.

## Uses

None.

## Used by

- [crate `ikarita`](../ikarita.md) · approximate · 2 relations of parts inside · [`src/commands/open/served.rs:88`](../../../../src/commands/open/served.rs#L88)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita("crate ikarita · library, binary"):::outside
  crate__ikarita_view__template["module template"]:::this
  crate__ikarita -.-> crate__ikarita_view__template
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
