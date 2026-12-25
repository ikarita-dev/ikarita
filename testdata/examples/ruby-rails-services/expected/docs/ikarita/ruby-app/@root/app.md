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

- REST `GET /` · [Ruby file `app/controllers/concerts_controller.rb`](app/controllers/concerts_controller~2erb.md) · [`app/controllers/concerts_controller.rb:3`](../../../../app/controllers/concerts_controller.rb#L3)
- REST `GET /concerts` · [Ruby file `app/controllers/concerts_controller.rb`](app/controllers/concerts_controller~2erb.md) · [`app/controllers/concerts_controller.rb:3`](../../../../app/controllers/concerts_controller.rb#L3)
- REST `GET /concerts/:id` · [Ruby file `app/controllers/concerts_controller.rb`](app/controllers/concerts_controller~2erb.md) · [`app/controllers/concerts_controller.rb:7`](../../../../app/controllers/concerts_controller.rb#L7)
- REST `POST /concerts` · [Ruby file `app/controllers/concerts_controller.rb`](app/controllers/concerts_controller~2erb.md) · [`app/controllers/concerts_controller.rb:11`](../../../../app/controllers/concerts_controller.rb#L11)
- Page `concerts/index.html.erb` · [Ruby file `app/controllers/concerts_controller.rb`](app/controllers/concerts_controller~2erb.md) · [`app/views/concerts/index.html.erb`](../../../../app/views/concerts/index.html.erb)
- Page `concerts/show.html.erb` · [Ruby file `app/controllers/concerts_controller.rb`](app/controllers/concerts_controller~2erb.md) · [`app/views/concerts/show.html.erb`](../../../../app/views/concerts/show.html.erb)

## Uses

- [PostgreSQL database `PostgreSQL`](../../data-store/database-postgresql.md) · exact · 1 relation of a part inside · [`app/models/application_record.rb:1`](../../../../app/models/application_record.rb#L1)
- [payment service `Stripe`](../../outside-service/service-stripe.md) · exact · 1 relation of a part inside · [`app/services/sell_ticket.rb:6`](../../../../app/services/sell_ticket.rb#L6)

## Used by

- [settings `config`](config.md) · exact · 1 relation of a part inside · [`config/routes.rb:2`](../../../../config/routes.rb#L2)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  ruby_app___Aroot__app["folder app"]:::this
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  ruby_app___Aroot__config --> ruby_app___Aroot__app
  ruby_app___Aroot__app --> data_store__database_postgresql
  ruby_app___Aroot__app --> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 4 parts inside, 3 related parts outside and 6 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  subgraph ruby_app___Aroot__app ["folder app"]
    ruby_app___Aroot__app__controllers["Rails controllers controllers"]
    ruby_app___Aroot__app__models["Rails models models"]
    ruby_app___Aroot__app__services["folder services"]
    ruby_app___Aroot__app__views["templates views"]
  end
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__services
  ruby_app___Aroot__app__controllers --> ruby_app___Aroot__app__views
  ruby_app___Aroot__app__models --> data_store__database_postgresql
  ruby_app___Aroot__app__services --> outside_service__service_stripe
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Rails controllers `app/controllers`](app/controllers.md) · No description yet. · uses 3, used by 1

### Row 2

- [Rails models `app/models`](app/models.md) · No description yet. · uses 1, used by 1
- [folder `app/services`](app/services.md) · No description yet. · uses 1, used by 1
- [templates `app/views`](app/views.md) · Templates: files `2 .erb`. · uses 0, used by 1
