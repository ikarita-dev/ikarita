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

- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- constants that Ruby finds through an ancestor or by a name in a string
- database packages that do not name their engine
  - [`admin/Gemfile:4`](../../admin/Gemfile#L4)
  - [`admin/app/models/application_record.rb:2`](../../admin/app/models/application_record.rb#L2)
  - [`admin/app/services/export.rb:7`](../../admin/app/services/export.rb#L7)
- entry points of frameworks with no pattern
- environment variables with a name that is not a fixed text
  - [`admin/app/services/export.rb:7`](../../admin/app/services/export.rb#L7)
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

6 of 12 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [folder `admin/app`](ruby-app/admin/app.md) · [`admin/app/models/application_record.rb`](../../admin/app/models/application_record.rb)
- [Rails models `admin/app/models`](ruby-app/admin/app/models.md) · [`admin/app/models/application_record.rb`](../../admin/app/models/application_record.rb)
- [folder `admin/app/services`](ruby-app/admin/app/services.md) · [`admin/app/services/export.rb`](../../admin/app/services/export.rb)
- [folder `api/app`](ruby-app/api/app.md) · [`api/app/jobs/receipt_job.rb`](../../api/app/jobs/receipt_job.rb)
- [Rails jobs `api/app/jobs`](ruby-app/api/app/jobs.md) · [`api/app/jobs/receipt_job.rb`](../../api/app/jobs/receipt_job.rb)
- [Rails models `api/app/models`](ruby-app/api/app/models.md) · [`api/app/models/application_record.rb`](../../api/app/models/application_record.rb)

## The top of the repository

The top of the repository has 7 parts and 5 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  data_store__database_redis[("Redis database Redis")]
  data_store__database_sqlite[("SQLite database SQLite")]
  ruby_app__admin("Rails app admin · website")
  ruby_app__api("Rails app api · website")
  outside_service__service_s3[/"object storage S3 storage"/]
  outside_service__service_stripe[/"payment service Stripe"/]
  ruby_app__admin --> outside_service__service_s3
  ruby_app__admin --> outside_service__service_stripe
  ruby_app__api --> data_store__database_postgresql
  ruby_app__api --> data_store__database_redis
  ruby_app__api --> data_store__database_sqlite
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores and the outside services are in the last rows.

### Row 1

- [Rails app `admin`](ruby-app/admin.md) · website · The back office of the shop. · uses 2, used by 0
- [Rails app `api`](ruby-app/api.md) · website · The public API of the orders. · uses 3, used by 0

### Row 2

- [PostgreSQL database `PostgreSQL`](data-store/database-postgresql.md) · PostgreSQL database. · uses 0, used by 1
- [Redis database `Redis`](data-store/database-redis.md) · Redis database. · uses 0, used by 1
- [SQLite database `SQLite`](data-store/database-sqlite.md) · SQLite database. · uses 0, used by 1

### Row 3

- [object storage `S3 storage`](outside-service/service-s3.md) · Object storage. · uses 0, used by 1
- [payment service `Stripe`](outside-service/service-stripe.md) · Payment service. · uses 0, used by 1
