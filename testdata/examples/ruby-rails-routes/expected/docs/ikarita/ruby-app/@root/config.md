---
type: Part
title: "settings config"
description: "Settings: files `2 .rb`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Rails app `.`](../@root.md) › settings `config`

# settings `config`

- Kind: settings
- Code: [`config/`](../../../../config/)

## What it does

- Files: `2 .rb`
- Folders: `initializers`

## Entry points and pages

None.

## Uses

- [Redis database `Redis`](../../data-store/database-redis.md) · exact · 1 relation of a part inside · [`config/routes.rb:37`](../../../../config/routes.rb#L37)
- [folder `app`](app.md) · exact · 10 relations of parts inside · [`config/routes.rb:25`](../../../../config/routes.rb#L25)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::this
  data_store__database_redis[("Redis database Redis")]:::outside
  ruby_app___Aroot__app["folder app"]
  ruby_app___Aroot__config --> data_store__database_redis
  ruby_app___Aroot__config --> ruby_app___Aroot__app
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  data_store__database_redis[("Redis database Redis")]:::outside
  ruby_app___Aroot__app["folder app"]:::outside
  subgraph ruby_app___Aroot__config ["settings config"]
    ruby_app___Aroot__config__routes_T2erb["routes routes.rb"]
  end
  ruby_app___Aroot__config__routes_T2erb --> data_store__database_redis
  ruby_app___Aroot__config__routes_T2erb --> ruby_app___Aroot__app
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [routes `config/routes.rb`](config/routes~2erb.md) · Routes. · uses 2, used by 0
