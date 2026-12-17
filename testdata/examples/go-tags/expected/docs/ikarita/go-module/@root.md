---
type: Part
title: "Go module example.com/tagged"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../README.md) › Go module `example.com/tagged`

# Go module `example.com/tagged`

- Kind: Go module
- Code: [`go.mod`](../../../go.mod)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [MongoDB database `MongoDB`](../data-store/database-mongodb.md) · exact · 1 relation of a part inside · [`store/store.go:13`](../../../store/store.go#L13)
- [MySQL database `MySQL`](../data-store/database-mysql.md) · exact · 1 relation of a part inside · [`store/store.go:6`](../../../store/store.go#L6)
- [PostgreSQL database `PostgreSQL`](../data-store/database-postgresql.md) · exact · 1 relation of a part inside · [`store/store.go:7`](../../../store/store.go#L7)
- [Redis database `Redis`](../data-store/database-redis.md) · exact · 1 relation of a part inside · [`store/store.go:11`](../../../store/store.go#L11)
- [SQLite database `SQLite`](../data-store/database-sqlite.md) · exact · 1 relation of a part inside · [`store/store.go:10`](../../../store/store.go#L10)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_mongodb[("MongoDB database MongoDB")]
  data_store__database_mysql[("MySQL database MySQL")]
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  data_store__database_redis[("Redis database Redis")]
  data_store__database_sqlite[("SQLite database SQLite")]
  go_module___Aroot{{"Go module example.com/tagged"}}:::this
  go_module___Aroot --> data_store__database_mongodb
  go_module___Aroot --> data_store__database_mysql
  go_module___Aroot --> data_store__database_postgresql
  go_module___Aroot --> data_store__database_redis
  go_module___Aroot --> data_store__database_sqlite
  classDef this stroke-width:3px
```

## Inside

This part has 6 parts inside, 5 related parts outside and 6 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Go package `agents`](@root/agents.md) · library · Package agents offers tools to agents. · uses 0, used by 0
- [Go package `cli`](@root/cli.md) · library · Package cli has the commands of the terminal. · uses 0, used by 0
- [Go package `router`](@root/router.md) · library · Package router routes the requests with chi. · uses 0, used by 0
- [Go package `store`](@root/store.md) · library · Package store keeps the data in databases. · uses 5, used by 0
- [Go package `web`](@root/web.md) · library · Package web answers the requests of the browser. · uses 1, used by 0

### Row 2

- [Go package `helpers`](@root/helpers.md) · library · Package helpers has small helpers and no tag. · uses 0, used by 1
