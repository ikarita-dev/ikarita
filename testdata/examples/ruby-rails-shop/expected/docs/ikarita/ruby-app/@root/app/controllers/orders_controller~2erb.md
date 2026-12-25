---
type: Part
title: "Ruby file app/controllers/orders_controller.rb"
description: "Shows an order and refunds it."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails controllers `app/controllers`](../controllers.md) › Ruby file `app/controllers/orders_controller.rb`

# Ruby file `app/controllers/orders_controller.rb`

- Kind: Ruby file
- Code: [`app/controllers/orders_controller.rb`](../../../../../../app/controllers/orders_controller.rb)
- Base class: `ApplicationController`

## What it does

> Shows an order and refunds it.

## Entry points and pages

- Page `orders/show.html.erb` · [`app/views/orders/show.html.erb`](../../../../../../app/views/orders/show.html.erb)

## Uses

- [Rails jobs `app/jobs`](../jobs.md) · approximate · 1 relation of a part inside · [`app/controllers/orders_controller.rb:9`](../../../../../../app/controllers/orders_controller.rb#L9)
- [Rails models `app/models`](../models.md) · approximate · 1 relation of a part inside · [`app/controllers/orders_controller.rb:4`](../../../../../../app/controllers/orders_controller.rb#L4)
- [folder `app/services`](../services.md) · approximate · 1 relation of a part inside · [`app/controllers/orders_controller.rb:8`](../../../../../../app/controllers/orders_controller.rb#L8)
- [templates `app/views`](../views.md) · exact · 1 relation of a part inside · [`app/controllers/orders_controller.rb:3`](../../../../../../app/controllers/orders_controller.rb#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers__orders_Ucontroller_T2erb["Ruby file orders_controller.rb"]:::this
  ruby_app___Aroot__app__jobs["Rails jobs jobs"]:::outside
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  ruby_app___Aroot__app__services["folder services"]:::outside
  ruby_app___Aroot__app__views["templates views"]:::outside
  ruby_app___Aroot__app__controllers__orders_Ucontroller_T2erb -.-> ruby_app___Aroot__app__jobs
  ruby_app___Aroot__app__controllers__orders_Ucontroller_T2erb -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__controllers__orders_Ucontroller_T2erb -.-> ruby_app___Aroot__app__services
  ruby_app___Aroot__app__controllers__orders_Ucontroller_T2erb --> ruby_app___Aroot__app__views
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
