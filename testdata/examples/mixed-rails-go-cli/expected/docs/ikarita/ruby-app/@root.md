---
type: Part
title: "Rails app ."
description: "The shop: orders, payments and receipts for small sellers."
x-ikarita-format: "1"
---

[Map](../README.md) › Rails app `.`

# Rails app `.`

- Kind: Rails app
- Output: website
- Code: [`config/application.rb`](../../../config/application.rb)
- Tags: `rails`, `stimulus-rails`, `turbo-rails`
- Module: `Shop`

## What it does

> The shop: orders, payments and receipts for small sellers.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../data-store/database-postgresql.md) · exact · package `pg` · [`Gemfile:4`](../../../Gemfile#L4)
- [Redis database `Redis`](../data-store/database-redis.md) · exact · package `sidekiq` · [`Gemfile:11`](../../../Gemfile#L11)
- [object storage `S3 storage`](../outside-service/service-s3.md) · exact · package `aws-sdk-s3` · [`Gemfile:10`](../../../Gemfile#L10)
- [payment service `Stripe`](../outside-service/service-stripe.md) · exact · package `stripe` · [`Gemfile:9`](../../../Gemfile#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  data_store__database_redis[("Redis database Redis")]
  ruby_app___Aroot("Rails app . · website"):::this
  outside_service__service_s3[/"object storage S3 storage"/]
  outside_service__service_stripe[/"payment service Stripe"/]
  ruby_app___Aroot --> data_store__database_postgresql
  ruby_app___Aroot --> data_store__database_redis
  ruby_app___Aroot --> outside_service__service_s3
  ruby_app___Aroot --> outside_service__service_stripe
  classDef this stroke-width:3px
```

## Inside

This part has 3 parts inside, 0 related parts outside and 1 relation.

```mermaid
flowchart TB
  subgraph ruby_app___Aroot ["Rails app . · website"]
    ruby_app___Aroot__config["settings config"]
    ruby_app___Aroot__app["folder app"]
    ruby_app___Aroot__lib["folder lib"]
  end
  ruby_app___Aroot__app -.-> ruby_app___Aroot__lib
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [settings `config`](@root/config.md) · Settings: files `1 .rb`. · uses 0, used by 0
- [folder `app`](@root/app.md) · No description yet. · uses 1, used by 0

### Row 2

- [folder `lib`](@root/lib.md) · No description yet. · uses 0, used by 1
