---
type: Part
title: "module ikarita::serve::top"
description: "The top of a file for the preview of the template view (23b, \"The top of a file\"; D350): the first 12 lines, each cut at 200 characters, and the line of the first import."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::serve`](../serve.md) › module `ikarita::serve::top`

# module `ikarita::serve::top`

- Kind: module
- Code: [`src/serve/top.rs`](../../../../../src/serve/top.rs)

## What it does

> The top of a file for the preview of the template view (23b, "The top
> of a file"; D350): the first 12 lines, each cut at 200 characters, and
> the line of the first import. The server reads the file of the
> working folder at the time of the request. The page never holds the
> text of the code.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita::serve::routes`](routes.md) · approximate · `use` line · [`src/serve/routes.rs:10`](../../../../../src/serve/routes.rs#L10)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita__serve__routes["module routes"]
  crate__ikarita__serve__top["module top"]:::this
  crate__ikarita__serve__routes -.-> crate__ikarita__serve__top
  classDef this stroke-width:3px
```
