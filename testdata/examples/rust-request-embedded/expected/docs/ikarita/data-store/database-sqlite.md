---
type: Part
title: "SQLite database SQLite"
description: "SQLite database."
x-ikarita-format: "1"
---

[Map](../README.md) › SQLite database `SQLite`

# SQLite database `SQLite`

- Kind: SQLite database
- Code: [`Cargo.toml:11`](../../../Cargo.toml#L11)

## Used for

`notice-board ›`

- [module `notice-board::pages`](../crate/notice-board/pages.md): The page of the notices. Package `rusqlite`.

## What it does

- Package: `rusqlite ^0.32 in Cargo.toml`

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [crate `notice-board`](../crate/notice-board.md) · exact · package `rusqlite`, and 1 relation of a part inside · [`Cargo.toml:11`](../../../Cargo.toml#L11)

## Neighbours

```mermaid
flowchart TB
  crate__notice_board("crate notice-board · binary")
  data_store__database_sqlite[("SQLite database SQLite")]:::this
  crate__notice_board --> data_store__database_sqlite
  classDef this stroke-width:3px
```
