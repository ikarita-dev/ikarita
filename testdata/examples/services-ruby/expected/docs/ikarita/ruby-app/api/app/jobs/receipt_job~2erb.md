---
type: Part
title: "Ruby file api/app/jobs/receipt_job.rb"
description: "Sends the receipt of an order."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `api`](../../../api.md) › [folder `api/app`](../../app.md) › [Rails jobs `api/app/jobs`](../jobs.md) › Ruby file `api/app/jobs/receipt_job.rb`

# Ruby file `api/app/jobs/receipt_job.rb`

- Kind: Ruby file
- Code: [`api/app/jobs/receipt_job.rb`](../../../../../../api/app/jobs/receipt_job.rb)

## What it does

> Sends the receipt of an order.

## Entry points and pages

None.

## Uses

- [Redis database `Redis`](../../../../data-store/database-redis.md) · exact · package `sidekiq` · [`api/app/jobs/receipt_job.rb:3`](../../../../../../api/app/jobs/receipt_job.rb#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_redis[("Redis database Redis")]:::outside
  ruby_app__api__app__jobs__receipt_Ujob_T2erb["Ruby file receipt_job.rb"]:::this
  ruby_app__api__app__jobs__receipt_Ujob_T2erb --> data_store__database_redis
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
