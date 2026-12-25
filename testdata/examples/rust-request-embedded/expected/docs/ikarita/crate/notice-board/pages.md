---
type: Part
title: "module notice-board::pages"
description: "The page of the notices."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `notice-board`](../notice-board.md) › module `notice-board::pages`

# module `notice-board::pages`

- Kind: module
- Code: [`src/pages/mod.rs`](../../../../src/pages/mod.rs)

## What it does

> The page of the notices.

## Entry points and pages

- REST `GET /` · [`src/pages/mod.rs:25`](../../../../src/pages/mod.rs#L25)
- REST `POST /notices/{id}/answers` · [`src/pages/mod.rs:26`](../../../../src/pages/mod.rs#L26)
- Page `board.html` · [`src/pages/mod.rs:12`](../../../../src/pages/mod.rs#L12)

## Uses

- [SQLite database `SQLite`](../../data-store/database-sqlite.md) · exact · package `rusqlite` · [`src/pages/mod.rs:7`](../../../../src/pages/mod.rs#L7)
- [module `notice-board::assets`](assets.md) · approximate · path in the code · [`src/pages/mod.rs:19`](../../../../src/pages/mod.rs#L19)
- [module `notice-board::mail`](mail.md) · approximate · path in the code · [`src/pages/mod.rs:41`](../../../../src/pages/mod.rs#L41)

Indirect: 2 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  crate__notice_board__assets["module assets"]
  crate__notice_board__mail["module mail"]
  crate__notice_board__pages["module pages"]:::this
  crate__notice_board__pages --> data_store__database_sqlite
  crate__notice_board__pages -.-> crate__notice_board__assets
  crate__notice_board__pages -.-> crate__notice_board__mail
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
