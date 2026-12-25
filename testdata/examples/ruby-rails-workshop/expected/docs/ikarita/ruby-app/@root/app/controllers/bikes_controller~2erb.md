---
type: Part
title: "Ruby file app/controllers/bikes_controller.rb"
description: "Shows each bike with its repairs, and adds a bike to a customer."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails controllers `app/controllers`](../controllers.md) › Ruby file `app/controllers/bikes_controller.rb`

# Ruby file `app/controllers/bikes_controller.rb`

- Kind: Ruby file
- Code: [`app/controllers/bikes_controller.rb`](../../../../../../app/controllers/bikes_controller.rb)
- Base class: `ApplicationController`

## What it does

> Shows each bike with its repairs, and adds a bike to a customer.

## Entry points and pages

- REST `GET /bikes` · [`app/controllers/bikes_controller.rb:5`](../../../../../../app/controllers/bikes_controller.rb#L5)
- REST `GET /bikes/:id` · [`app/controllers/bikes_controller.rb:9`](../../../../../../app/controllers/bikes_controller.rb#L9)
- REST `GET /bikes/:id/edit` · [`app/controllers/bikes_controller.rb:17`](../../../../../../app/controllers/bikes_controller.rb#L17)
- REST `GET /customers/:customer_id/bikes/new` · [`app/controllers/bikes_controller.rb:13`](../../../../../../app/controllers/bikes_controller.rb#L13)
- REST `PATCH /bikes/:id` · [`app/controllers/bikes_controller.rb:30`](../../../../../../app/controllers/bikes_controller.rb#L30)
- REST `POST /customers/:customer_id/bikes` · [`app/controllers/bikes_controller.rb:20`](../../../../../../app/controllers/bikes_controller.rb#L20)
- REST `PUT /bikes/:id` · [`app/controllers/bikes_controller.rb:30`](../../../../../../app/controllers/bikes_controller.rb#L30)
- Page `bikes/edit.html.erb` · [`app/views/bikes/edit.html.erb`](../../../../../../app/views/bikes/edit.html.erb)
- Page `bikes/index.html.erb` · [`app/views/bikes/index.html.erb`](../../../../../../app/views/bikes/index.html.erb)
- Page `bikes/new.html.erb` · [`app/views/bikes/new.html.erb`](../../../../../../app/views/bikes/new.html.erb)
- Page `bikes/show.html.erb` · [`app/views/bikes/show.html.erb`](../../../../../../app/views/bikes/show.html.erb)

## Uses

- [Rails models `app/models`](../models.md) · approximate · 2 relations of parts inside · [`app/controllers/bikes_controller.rb:6`](../../../../../../app/controllers/bikes_controller.rb#L6)
- [templates `app/views`](../views.md) · exact · 1 relation of a part inside · [`app/controllers/bikes_controller.rb:5`](../../../../../../app/controllers/bikes_controller.rb#L5)

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.rb:7`](../../../../../../config/routes.rb#L7)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__controllers__bikes_Ucontroller_T2erb["Ruby file bikes_controller.rb"]:::this
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  ruby_app___Aroot__app__views["templates views"]:::outside
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__bikes_Ucontroller_T2erb
  ruby_app___Aroot__app__controllers__bikes_Ucontroller_T2erb -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__controllers__bikes_Ucontroller_T2erb --> ruby_app___Aroot__app__views
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
