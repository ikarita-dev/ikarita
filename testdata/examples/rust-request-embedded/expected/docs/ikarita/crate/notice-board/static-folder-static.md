---
type: Part
title: "static folder assets/static"
description: "Static folder: files `1 .css, 1 .woff2`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `notice-board`](../notice-board.md) › static folder `assets/static`

# static folder `assets/static`

- Kind: static folder
- Code: [`assets/static/`](../../../../assets/static/)

## What it does

- Files: `1 .css, 1 .woff2`
- Folders: `fonts`

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `notice-board::assets`](assets.md) · exact · serves `assets/static`, reads `static` · [`src/assets.rs:18`](../../../../src/assets.rs#L18)

Indirect: 1 more part, through the parts above.

## Addresses to check

- `board.css`: approximate: `/`

## Neighbours

```mermaid
flowchart TB
  crate__notice_board__assets["module assets"]
  crate__notice_board__static_folder_static["static folder static"]:::this
  crate__notice_board__assets --> crate__notice_board__static_folder_static
  classDef this stroke-width:3px
```
