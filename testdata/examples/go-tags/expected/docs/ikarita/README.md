---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## What the map did not look for

- Go code that build constraints exclude for linux/amd64
- Go imports that a replace directive sends to a different module
- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- cobra command trees across Go packages
- collections that Go code uses in MongoDB
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- routes of Fiber
- routes of httprouter
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- static folders of Go code in a library other than net/http, Gin, Echo and Fiber
- tables that Go code uses through Bun
- tables that Go code uses through ent
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

1 of 7 parts has no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Go module `example.com/tagged`](go-module/@root.md) · [`go.mod`](../../go.mod)

## The top of the repository

The top of the repository has 6 parts and 5 relations.

```mermaid
flowchart TB
  data_store__database_mongodb[("MongoDB database MongoDB")]
  data_store__database_mysql[("MySQL database MySQL")]
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  data_store__database_redis[("Redis database Redis")]
  data_store__database_sqlite[("SQLite database SQLite")]
  go_module___Aroot{{"Go module example.com/tagged"}}
  go_module___Aroot --> data_store__database_mongodb
  go_module___Aroot --> data_store__database_mysql
  go_module___Aroot --> data_store__database_postgresql
  go_module___Aroot --> data_store__database_redis
  go_module___Aroot --> data_store__database_sqlite
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Go module `example.com/tagged`](go-module/@root.md) · No description yet. · uses 5, used by 0

### Row 2

- [MongoDB database `MongoDB`](data-store/database-mongodb.md) · MongoDB database. · uses 0, used by 1
- [MySQL database `MySQL`](data-store/database-mysql.md) · MySQL database. · uses 0, used by 1
- [PostgreSQL database `PostgreSQL`](data-store/database-postgresql.md) · PostgreSQL database. · uses 0, used by 1
- [Redis database `Redis`](data-store/database-redis.md) · Redis database. · uses 0, used by 1
- [SQLite database `SQLite`](data-store/database-sqlite.md) · SQLite database. · uses 0, used by 1
