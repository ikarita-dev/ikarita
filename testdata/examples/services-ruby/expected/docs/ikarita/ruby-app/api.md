---
type: Part
title: "Rails app api"
description: "The public API of the orders."
x-ikarita-format: "1"
---

[Map](../README.md) › Rails app `api`

# Rails app `api`

- Kind: Rails app
- Output: website
- Code: [`api/config/application.rb`](../../../api/config/application.rb)
- Tags: `rails`
- Module: `Api`

## What it does

> The public API of the orders.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../data-store/database-postgresql.md) · exact · package `pg`, and 1 relation of a part inside · [`api/Gemfile:4`](../../../api/Gemfile#L4)
- [Redis database `Redis`](../data-store/database-redis.md) · exact · package `sidekiq`, and 1 relation of a part inside · [`api/Gemfile:5`](../../../api/Gemfile#L5)
- [SQLite database `SQLite`](../data-store/database-sqlite.md) · exact · 1 relation of a part inside · [`api/app/models/application_record.rb:2`](../../../api/app/models/application_record.rb#L2)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  data_store__database_redis[("Redis database Redis")]
  data_store__database_sqlite[("SQLite database SQLite")]
  ruby_app__api("Rails app api · website"):::this
  ruby_app__api --> data_store__database_postgresql
  ruby_app__api --> data_store__database_redis
  ruby_app__api --> data_store__database_sqlite
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  data_store__database_redis[("Redis database Redis")]:::outside
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  subgraph ruby_app__api ["Rails app api · website"]
    ruby_app__api__config["settings config"]
    ruby_app__api__app["folder app"]
  end
  ruby_app__api__app --> data_store__database_postgresql
  ruby_app__api__app --> data_store__database_redis
  ruby_app__api__app --> data_store__database_sqlite
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [settings `api/config`](api/config.md) · Settings: files `1 .rb, 1 .yml`. · uses 0, used by 0
- [folder `api/app`](api/app.md) · No description yet. · uses 3, used by 0
