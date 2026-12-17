---
type: Part
title: "Go package store"
description: "Package store keeps the data in databases."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `example.com/tagged`](../@root.md) › Go package `store`

# Go package `store`

- Kind: Go package
- Output: library
- Code: [`store/store.go`](../../../../store/store.go)
- Tags: `bun`, `ent`, `go-redis`, `go-sqlite3`, `gorm`, `mongo-driver`, `mysql`, `pgx`, `pq`, `sqlite`, `sqlx`

## What it does

> Package store keeps the data in databases.

## Entry points and pages

None.

## Uses

- [MongoDB database `MongoDB`](../../data-store/database-mongodb.md) · exact · package `go.mongodb.org/mongo-driver/mongo` · [`store/store.go:13`](../../../../store/store.go#L13)
- [MySQL database `MySQL`](../../data-store/database-mysql.md) · exact · package `github.com/go-sql-driver/mysql` · [`store/store.go:6`](../../../../store/store.go#L6)
- [PostgreSQL database `PostgreSQL`](../../data-store/database-postgresql.md) · exact · package `github.com/jackc/pgx/v5`, package `github.com/lib/pq` · [`store/store.go:7`](../../../../store/store.go#L7)
- [Redis database `Redis`](../../data-store/database-redis.md) · exact · package `github.com/redis/go-redis/v9` · [`store/store.go:11`](../../../../store/store.go#L11)
- [SQLite database `SQLite`](../../data-store/database-sqlite.md) · exact · package `github.com/mattn/go-sqlite3`, package `modernc.org/sqlite` · [`store/store.go:10`](../../../../store/store.go#L10)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_mongodb[("MongoDB database MongoDB")]:::outside
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  data_store__database_redis[("Redis database Redis")]:::outside
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  go_module___Aroot__store[["Go package store · library"]]:::this
  go_module___Aroot__store --> data_store__database_mongodb
  go_module___Aroot__store --> data_store__database_mysql
  go_module___Aroot__store --> data_store__database_postgresql
  go_module___Aroot__store --> data_store__database_redis
  go_module___Aroot__store --> data_store__database_sqlite
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
