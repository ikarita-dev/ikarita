---
type: Part
title: "crate notice-board"
description: "A board of notices that answers in one program with its files."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `notice-board`

# crate `notice-board`

- Kind: crate
- Output: binary
- Code: [`src/main.rs`](../../../src/main.rs)
- Tags: `askama`, `axum`, `rusqlite`

## What it does

> A board of notices that answers in one program with its files.

## Entry points and pages

- REST `GET /` · [module `notice-board::pages`](notice-board/pages.md) · [`src/pages/mod.rs:25`](../../../src/pages/mod.rs#L25)
- REST `POST /notices/{id}/answers` · [module `notice-board::pages`](notice-board/pages.md) · [`src/pages/mod.rs:26`](../../../src/pages/mod.rs#L26)
- Page `board.html` · [module `notice-board::pages`](notice-board/pages.md) · [`src/pages/mod.rs:12`](../../../src/pages/mod.rs#L12)

## Uses

- [SQLite database `SQLite`](../data-store/database-sqlite.md) · exact · package `rusqlite`, and 1 relation of a part inside · [`Cargo.toml:11`](../../../Cargo.toml#L11)
- [e-mail server `SMTP`](../outside-service/service-smtp.md) · exact · package `lettre`, and 1 relation of a part inside · [`Cargo.toml:10`](../../../Cargo.toml#L10)

## Used by

None.

## Addresses to check

- `assets/generated/app.js`: approximate: `/`
- `templates/board.html`: `/`

## Neighbours

```mermaid
flowchart TB
  crate__notice_board("crate notice-board · binary"):::this
  data_store__database_sqlite[("SQLite database SQLite")]
  outside_service__service_smtp[/"e-mail server SMTP"/]
  crate__notice_board --> data_store__database_sqlite
  crate__notice_board --> outside_service__service_smtp
  classDef this stroke-width:3px
```

## Inside

This part has 4 parts inside, 2 related parts outside and 5 relations.

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  outside_service__service_smtp[/"e-mail server SMTP"/]:::outside
  subgraph crate__notice_board ["crate notice-board · binary"]
    crate__notice_board__assets["module assets"]
    crate__notice_board__mail["module mail"]
    crate__notice_board__pages["module pages"]
    crate__notice_board__static_folder_static["static folder static"]
  end
  crate__notice_board__assets --> crate__notice_board__static_folder_static
  crate__notice_board__mail --> outside_service__service_smtp
  crate__notice_board__pages --> data_store__database_sqlite
  crate__notice_board__pages -.-> crate__notice_board__assets
  crate__notice_board__pages -.-> crate__notice_board__mail
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `notice-board::pages`](notice-board/pages.md) · The page of the notices. · uses 3, used by 0

### Row 2

- [module `notice-board::assets`](notice-board/assets.md) · The files for the browser, written by a program that builds them. · uses 1, used by 1
- [module `notice-board::mail`](notice-board/mail.md) · Tells a person by e-mail that a notice has an answer. · uses 1, used by 1
- [static folder `assets/static`](notice-board/static-folder-static.md) · Static folder: files `1 .css, 1 .woff2`. · uses 0, used by 1
