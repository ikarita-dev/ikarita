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

- REST `GET /beds` · [Ruby file `app/controllers/beds_controller.rb`](app/controllers/beds_controller~2erb.md) · [`app/controllers/beds_controller.rb:2`](../../../../app/controllers/beds_controller.rb#L2)

## Uses

- [PostgreSQL database `PostgreSQL`](../../data-store/database-postgresql.md) · exact · 1 relation of a part inside · [`app/models/application_record.rb:1`](../../../../app/models/application_record.rb#L1)

## Used by

- [settings `config`](config.md) · exact · 1 relation of a part inside · [`config/routes.rb:2`](../../../../config/routes.rb#L2)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  ruby_app___Aroot__app["folder app"]:::this
  ruby_app___Aroot__config --> ruby_app___Aroot__app
  ruby_app___Aroot__app --> data_store__database_postgresql
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 2 related parts outside and 3 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  subgraph ruby_app___Aroot__app ["folder app"]
    ruby_app___Aroot__app__controllers["Rails controllers controllers"]
    ruby_app___Aroot__app__models["Rails models models"]
  end
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__models --> data_store__database_postgresql
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Rails controllers `app/controllers`](app/controllers.md) · No description yet. · uses 1, used by 1

### Row 2

- [Rails models `app/models`](app/models.md) · No description yet. · uses 1, used by 1
