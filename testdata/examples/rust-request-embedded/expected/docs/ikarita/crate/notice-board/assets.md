---
type: Part
title: "module notice-board::assets"
description: "The files for the browser, written by a program that builds them."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `notice-board`](../notice-board.md) › module `notice-board::assets`

# module `notice-board::assets`

- Kind: module
- Code: [`src/assets.rs`](../../../../src/assets.rs)

## What it does

> The files for the browser, written by a program that builds them.

## Entry points and pages

None.

## Uses

- [static folder `assets/static`](static-folder-static.md) · exact · serves `assets/static`, reads `static` · [`src/assets.rs:18`](../../../../src/assets.rs#L18)

## Used by

- [module `notice-board::pages`](pages.md) · approximate · path in the code · [`src/pages/mod.rs:19`](../../../../src/pages/mod.rs#L19)

## Neighbours

```mermaid
flowchart TB
  crate__notice_board__assets["module assets"]:::this
  crate__notice_board__pages["module pages"]
  crate__notice_board__static_folder_static["static folder static"]
  crate__notice_board__assets --> crate__notice_board__static_folder_static
  crate__notice_board__pages -.-> crate__notice_board__assets
  classDef this stroke-width:3px
```
