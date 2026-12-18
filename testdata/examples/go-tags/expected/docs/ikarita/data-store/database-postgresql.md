---
type: Part
title: "PostgreSQL database PostgreSQL"
description: "PostgreSQL database."
x-ikarita-format: "1"
---

[Map](../README.md) › PostgreSQL database `PostgreSQL`

# PostgreSQL database `PostgreSQL`

- Kind: PostgreSQL database
- Code: [`store/store.go:7`](../../../store/store.go#L7)

## Used for

`example.com/tagged ›`

- [Go package `store`](../go-module/@root/store.md): Package store keeps the data in databases. Package `github.com/jackc/pgx/v5`, package `github.com/lib/pq`.

## What it does

- Package: `github.com/jackc/pgx/v5 in go.mod`
- Package: `github.com/lib/pq in go.mod`

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [Go module `example.com/tagged`](../go-module/@root.md) · exact · 1 relation of a part inside · [`store/store.go:7`](../../../store/store.go#L7)

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::this
  go_module___Aroot{{"Go module example.com/tagged"}}
  go_module___Aroot --> data_store__database_postgresql
  classDef this stroke-width:3px
```
