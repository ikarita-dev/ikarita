---
type: Part
title: "Ruby file app/controllers/orders_controller.rb"
description: "Shows an order and refunds it."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `shop`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/controllers`](../controllers.md) › Ruby file `app/controllers/orders_controller.rb`

# Ruby file `app/controllers/orders_controller.rb`

- Kind: Ruby file
- Code: [`app/controllers/orders_controller.rb`](../../../../../../app/controllers/orders_controller.rb)

## What it does

> Shows an order and refunds it.

## Entry points and pages

None.

## Uses

- [Ruby file `app/controllers/application_controller.rb`](application_controller~2erb.md) · approximate · constant `ApplicationController` · [`app/controllers/orders_controller.rb:2`](../../../../../../app/controllers/orders_controller.rb#L2)
- [folder `app/jobs`](../jobs.md) · approximate · 1 relation of a part inside · [`app/controllers/orders_controller.rb:9`](../../../../../../app/controllers/orders_controller.rb#L9)
- [folder `app/models`](../models.md) · approximate · 1 relation of a part inside · [`app/controllers/orders_controller.rb:4`](../../../../../../app/controllers/orders_controller.rb#L4)
- [folder `app/services`](../services.md) · approximate · 1 relation of a part inside · [`app/controllers/orders_controller.rb:8`](../../../../../../app/controllers/orders_controller.rb#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers__application_Ucontroller_T2erb["Ruby file application_controller.rb"]
  ruby_app___Aroot__app__controllers__orders_Ucontroller_T2erb["Ruby file orders_controller.rb"]:::this
  ruby_app___Aroot__app__jobs["folder jobs"]:::outside
  ruby_app___Aroot__app__models["folder models"]:::outside
  ruby_app___Aroot__app__services["folder services"]:::outside
  ruby_app___Aroot__app__controllers__orders_Ucontroller_T2erb -.-> ruby_app___Aroot__app__controllers__application_Ucontroller_T2erb
  ruby_app___Aroot__app__controllers__orders_Ucontroller_T2erb -.-> ruby_app___Aroot__app__jobs
  ruby_app___Aroot__app__controllers__orders_Ucontroller_T2erb -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__controllers__orders_Ucontroller_T2erb -.-> ruby_app___Aroot__app__services
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
