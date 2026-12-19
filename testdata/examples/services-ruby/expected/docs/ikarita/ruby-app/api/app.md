---
type: Part
title: "folder api/app"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Rails app `api`](../api.md) › folder `api/app`

# folder `api/app`

- Kind: folder
- Code: [`api/app/jobs/receipt_job.rb`](../../../../api/app/jobs/receipt_job.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../data-store/database-postgresql.md) · exact · 1 relation of a part inside · [`api/app/models/application_record.rb:2`](../../../../api/app/models/application_record.rb#L2)
- [Redis database `Redis`](../../data-store/database-redis.md) · exact · 1 relation of a part inside · [`api/app/jobs/receipt_job.rb:3`](../../../../api/app/jobs/receipt_job.rb#L3)
- [SQLite database `SQLite`](../../data-store/database-sqlite.md) · exact · 1 relation of a part inside · [`api/app/models/application_record.rb:2`](../../../../api/app/models/application_record.rb#L2)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  data_store__database_redis[("Redis database Redis")]:::outside
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  ruby_app__api__app["folder app"]:::this
  ruby_app__api__app --> data_store__database_postgresql
  ruby_app__api__app --> data_store__database_redis
  ruby_app__api__app --> data_store__database_sqlite
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  data_store__database_redis[("Redis database Redis")]:::outside
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  subgraph ruby_app__api__app ["folder app"]
    ruby_app__api__app__jobs["Rails jobs jobs"]
    ruby_app__api__app__models["Rails models models"]
  end
  ruby_app__api__app__jobs --> data_store__database_redis
  ruby_app__api__app__models --> data_store__database_postgresql
  ruby_app__api__app__models --> data_store__database_sqlite
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Rails jobs `api/app/jobs`](app/jobs.md) · No description in the code. · uses 1, used by 0
- [Rails models `api/app/models`](app/models.md) · No description in the code. · uses 2, used by 0
