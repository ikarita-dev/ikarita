---
type: Part
title: "routes config/routes.rb"
description: "Routes."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `.`](../../@root.md) › [settings `config`](../config.md) › routes `config/routes.rb`

# routes `config/routes.rb`

- Kind: routes
- Code: [`config/routes.rb`](../../../../../config/routes.rb)

## What it does

- URLs: `22, 9 of them under /patients`

## Entry points and pages

None.

## Uses

- [Redis database `Redis`](../../../data-store/database-redis.md) · exact · package `sidekiq` · [`config/routes.rb:37`](../../../../../config/routes.rb#L37)
- [folder `app`](../app.md) · exact · 10 relations of parts inside · [`config/routes.rb:25`](../../../../../config/routes.rb#L25)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_redis[("Redis database Redis")]:::outside
  ruby_app___Aroot__config__routes_T2erb["routes routes.rb"]:::this
  ruby_app___Aroot__app["folder app"]:::outside
  ruby_app___Aroot__config__routes_T2erb --> data_store__database_redis
  ruby_app___Aroot__config__routes_T2erb --> ruby_app___Aroot__app
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
