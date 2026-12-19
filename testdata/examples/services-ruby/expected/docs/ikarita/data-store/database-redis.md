---
type: Part
title: "Redis database Redis"
description: "Redis database."
x-ikarita-format: "1"
---

[Map](../README.md) › Redis database `Redis`

# Redis database `Redis`

- Kind: Redis database
- Code: [`api/Gemfile:5`](../../../api/Gemfile#L5)

## Used for

`api › app › jobs ›`

- [Ruby file `api/app/jobs/receipt_job.rb`](../ruby-app/api/app/jobs/receipt_job~2erb.md): Sends the receipt of an order. Package `sidekiq`.

## What it does

- Package: `sidekiq in api/Gemfile`
- Package: `sidekiq ~> 7.3 in api/Gemfile`

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [Rails app `api`](../ruby-app/api.md) · exact · package `sidekiq`, and 1 relation of a part inside · [`api/Gemfile:5`](../../../api/Gemfile#L5)

## Neighbours

```mermaid
flowchart TB
  data_store__database_redis[("Redis database Redis")]:::this
  ruby_app__api("Rails app api · website")
  ruby_app__api --> data_store__database_redis
  classDef this stroke-width:3px
```
