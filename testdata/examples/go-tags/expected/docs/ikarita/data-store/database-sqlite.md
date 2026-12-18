---
type: Part
title: "SQLite database SQLite"
description: "SQLite database."
x-ikarita-format: "1"
---

[Map](../README.md) › SQLite database `SQLite`

# SQLite database `SQLite`

- Kind: SQLite database
- Code: [`store/store.go:10`](../../../store/store.go#L10)

## Used for

`example.com/tagged ›`

- [Go package `store`](../go-module/@root/store.md): Package store keeps the data in databases. Package `github.com/mattn/go-sqlite3`, package `modernc.org/sqlite`.

## What it does

- Package: `github.com/mattn/go-sqlite3 in go.mod`
- Package: `modernc.org/sqlite in go.mod`

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [Go module `example.com/tagged`](../go-module/@root.md) · exact · 1 relation of a part inside · [`store/store.go:10`](../../../store/store.go#L10)

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::this
  go_module___Aroot{{"Go module example.com/tagged"}}
  go_module___Aroot --> data_store__database_sqlite
  classDef this stroke-width:3px
```
