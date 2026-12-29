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

- Go code that build constraints exclude for linux/amd64
- Go imports that a replace directive sends to a different module
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- constants that Ruby finds through an ancestor or by a name in a string
- database packages that do not name their engine
  - [`app/models/application_record.rb:1`](../../app/models/application_record.rb#L1)
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- static folders of Go code in a library other than net/http, Gin, Echo and Fiber
- tests, examples, benchmarks and build scripts
- the path of a request through the code
- the tables of a Rails app with no db/schema.rb and no db/structure.sql
  - [`config/application.rb`](../../config/application.rb)
- the tables of a database, and the code that reads or writes them

## Descriptions

5 of 11 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Ruby file `app/models/application_record.rb`](ruby-app/@root/app/models/application_record~2erb.md) · [`app/models/application_record.rb`](../../app/models/application_record.rb)
- [folder `app`](ruby-app/@root/app.md) · [`app/models/application_record.rb`](../../app/models/application_record.rb)
- [Rails models `app/models`](ruby-app/@root/app/models.md) · [`app/models/application_record.rb`](../../app/models/application_record.rb)
- [Rails concerns `app/models/concerns`](ruby-app/@root/app/models/concerns.md) · [`app/models/concerns/priceable.rb`](../../app/models/concerns/priceable.rb)
- [folder `lib`](ruby-app/@root/lib.md) · [`lib/tax_table.rb`](../../lib/tax_table.rb)

## The top of the repository

The top of the repository has 6 parts and 4 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  data_store__database_redis[("Redis database Redis")]
  go_module__cli{{"Go module cli"}}
  ruby_app___Aroot("Rails app . · website")
  outside_service__service_s3[/"object storage S3 storage"/]
  outside_service__service_stripe[/"payment service Stripe"/]
  ruby_app___Aroot --> data_store__database_postgresql
  ruby_app___Aroot --> data_store__database_redis
  ruby_app___Aroot --> outside_service__service_s3
  ruby_app___Aroot --> outside_service__service_stripe
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores and the outside services are in the last rows.

### Row 1

- [Go module `cli`](go-module/cli.md) · Package main is the command line of the shop. · uses 0, used by 0
- [Rails app `.`](ruby-app/@root.md) · website · The shop: orders, payments and receipts for small sellers. · uses 4, used by 0

### Row 2

- [PostgreSQL database `PostgreSQL`](data-store/database-postgresql.md) · PostgreSQL database. · uses 0, used by 1
- [Redis database `Redis`](data-store/database-redis.md) · Redis database. · uses 0, used by 1

### Row 3

- [object storage `S3 storage`](outside-service/service-s3.md) · Object storage. · uses 0, used by 1
- [payment service `Stripe`](outside-service/service-stripe.md) · Payment service. · uses 0, used by 1
