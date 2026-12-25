---
type: Part
title: "folder app"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Rails app `.`](../@root.md) › folder `app`

# folder `app`

- Kind: folder
- Code: [`app/controllers/application_controller.rb`](../../../../app/controllers/application_controller.rb)

## What it does

No description yet.

## Entry points and pages

- Page `orders/show.html.erb` · [Ruby file `app/controllers/orders_controller.rb`](app/controllers/orders_controller~2erb.md) · [`app/views/orders/show.html.erb`](../../../../app/views/orders/show.html.erb)

## Uses

- [PostgreSQL database `PostgreSQL`](../../data-store/database-postgresql.md) · exact · 1 relation of a part inside · [`app/models/application_record.rb:1`](../../../../app/models/application_record.rb#L1)
- [folder `lib`](lib.md) · approximate · 1 relation of a part inside · [`app/models/order.rb:10`](../../../../app/models/order.rb#L10)
- [object storage `S3 storage`](../../outside-service/service-s3.md) · exact · 1 relation of a part inside · [`app/jobs/receipt_job.rb:4`](../../../../app/jobs/receipt_job.rb#L4)
- [payment service `Stripe`](../../outside-service/service-stripe.md) · exact · 1 relation of a part inside · [`app/services/billing/refund.rb:9`](../../../../app/services/billing/refund.rb#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  ruby_app___Aroot__app["folder app"]:::this
  ruby_app___Aroot__lib["folder lib"]
  outside_service__service_s3[/"object storage S3 storage"/]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  ruby_app___Aroot__app --> data_store__database_postgresql
  ruby_app___Aroot__app -.-> ruby_app___Aroot__lib
  ruby_app___Aroot__app --> outside_service__service_s3
  ruby_app___Aroot__app --> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 6 parts inside, 4 related parts outside and 9 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  ruby_app___Aroot__lib["folder lib"]:::outside
  outside_service__service_s3[/"object storage S3 storage"/]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  subgraph ruby_app___Aroot__app ["folder app"]
    ruby_app___Aroot__app__javascript["browser code javascript"]
    ruby_app___Aroot__app__controllers["Rails controllers controllers"]
    ruby_app___Aroot__app__jobs["Rails jobs jobs"]
    ruby_app___Aroot__app__models["Rails models models"]
    ruby_app___Aroot__app__services["folder services"]
    ruby_app___Aroot__app__views["templates views"]
  end
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__jobs
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__services
  ruby_app___Aroot__app__controllers --> ruby_app___Aroot__app__views
  ruby_app___Aroot__app__jobs --> outside_service__service_s3
  ruby_app___Aroot__app__models --> data_store__database_postgresql
  ruby_app___Aroot__app__models -.-> ruby_app___Aroot__lib
  ruby_app___Aroot__app__services -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__services --> outside_service__service_stripe
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [browser code `app/javascript`](app/javascript.md) · No description yet. · uses 0, used by 0
- [Rails controllers `app/controllers`](app/controllers.md) · No description yet. · uses 4, used by 0

### Row 2

- [Rails jobs `app/jobs`](app/jobs.md) · No description yet. · uses 1, used by 1
- [Rails models `app/models`](app/models.md) · No description yet. · uses 2, used by 2
- [folder `app/services`](app/services.md) · No description yet. · uses 2, used by 1
- [templates `app/views`](app/views.md) · Templates: files `1 .erb`. · uses 0, used by 1
