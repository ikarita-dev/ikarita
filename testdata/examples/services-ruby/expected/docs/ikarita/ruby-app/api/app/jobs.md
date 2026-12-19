---
type: Part
title: "Rails jobs api/app/jobs"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `api`](../../api.md) › [folder `api/app`](../app.md) › Rails jobs `api/app/jobs`

# Rails jobs `api/app/jobs`

- Kind: Rails jobs
- Code: [`api/app/jobs/receipt_job.rb`](../../../../../api/app/jobs/receipt_job.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [Redis database `Redis`](../../../data-store/database-redis.md) · exact · 1 relation of a part inside · [`api/app/jobs/receipt_job.rb:3`](../../../../../api/app/jobs/receipt_job.rb#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_redis[("Redis database Redis")]:::outside
  ruby_app__api__app__jobs["Rails jobs jobs"]:::this
  ruby_app__api__app__jobs --> data_store__database_redis
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  data_store__database_redis[("Redis database Redis")]:::outside
  subgraph ruby_app__api__app__jobs ["Rails jobs jobs"]
    ruby_app__api__app__jobs__receipt_Ujob_T2erb["Ruby file receipt_job.rb"]
  end
  ruby_app__api__app__jobs__receipt_Ujob_T2erb --> data_store__database_redis
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `api/app/jobs/receipt_job.rb`](jobs/receipt_job~2erb.md) · Sends the receipt of an order. · uses 1, used by 0
