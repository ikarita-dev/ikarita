---
type: Part
title: "Redis database Redis"
description: "Redis database."
x-ikarita-format: "1"
---

[Map](../README.md) › Redis database `Redis`

# Redis database `Redis`

- Kind: Redis database
- Code: [`Gemfile:11`](../../../Gemfile#L11)

## Used for

- [Rails app `.`](../ruby-app/@root.md): The shop: orders, payments and receipts for small sellers. Package `sidekiq`.

## What it does

- Package: `sidekiq in Gemfile`

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [Rails app `.`](../ruby-app/@root.md) · exact · package `sidekiq` · [`Gemfile:11`](../../../Gemfile#L11)

## Neighbours

```mermaid
flowchart TB
  data_store__database_redis[("Redis database Redis")]:::this
  ruby_app___Aroot("Rails app . · website")
  ruby_app___Aroot --> data_store__database_redis
  classDef this stroke-width:3px
```
