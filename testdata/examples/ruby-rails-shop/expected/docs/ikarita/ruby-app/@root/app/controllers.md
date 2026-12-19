---
type: Part
title: "folder app/controllers"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `shop`](../../@root.md) › [folder `app`](../app.md) › folder `app/controllers`

# folder `app/controllers`

- Kind: folder
- Code: [`app/controllers/application_controller.rb`](../../../../../app/controllers/application_controller.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [folder `app/jobs`](jobs.md) · approximate · 1 relation of a part inside · [`app/controllers/orders_controller.rb:9`](../../../../../app/controllers/orders_controller.rb#L9)
- [folder `app/models`](models.md) · approximate · 1 relation of a part inside · [`app/controllers/orders_controller.rb:4`](../../../../../app/controllers/orders_controller.rb#L4)
- [folder `app/services`](services.md) · approximate · 1 relation of a part inside · [`app/controllers/orders_controller.rb:8`](../../../../../app/controllers/orders_controller.rb#L8)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["folder controllers"]:::this
  ruby_app___Aroot__app__jobs["folder jobs"]
  ruby_app___Aroot__app__models["folder models"]
  ruby_app___Aroot__app__services["folder services"]
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__jobs
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__services
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 3 related parts outside and 4 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__app__jobs["folder jobs"]:::outside
  ruby_app___Aroot__app__models["folder models"]:::outside
  ruby_app___Aroot__app__services["folder services"]:::outside
  subgraph ruby_app___Aroot__app__controllers ["folder controllers"]
    ruby_app___Aroot__app__controllers__application_Ucontroller_T2erb["Ruby file application_controller.rb"]
    ruby_app___Aroot__app__controllers__orders_Ucontroller_T2erb["Ruby file orders_controller.rb"]
  end
  ruby_app___Aroot__app__controllers__orders_Ucontroller_T2erb -.-> ruby_app___Aroot__app__controllers__application_Ucontroller_T2erb
  ruby_app___Aroot__app__controllers__orders_Ucontroller_T2erb -.-> ruby_app___Aroot__app__jobs
  ruby_app___Aroot__app__controllers__orders_Ucontroller_T2erb -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__controllers__orders_Ucontroller_T2erb -.-> ruby_app___Aroot__app__services
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/controllers/orders_controller.rb`](controllers/orders_controller~2erb.md) · Shows an order and refunds it. · uses 4, used by 0

### Row 2

- [Ruby file `app/controllers/application_controller.rb`](controllers/application_controller~2erb.md) · The base of each controller of the shop. · uses 0, used by 1
