---
type: Part
title: "Ruby file app/controllers/customers_controller.rb"
description: "Keeps the names and the addresses of the customers."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails controllers `app/controllers`](../controllers.md) › Ruby file `app/controllers/customers_controller.rb`

# Ruby file `app/controllers/customers_controller.rb`

- Kind: Ruby file
- Code: [`app/controllers/customers_controller.rb`](../../../../../../app/controllers/customers_controller.rb)
- Base class: `ApplicationController`

## What it does

> Keeps the names and the addresses of the customers.

## Entry points and pages

- REST `GET /customers` · [`app/controllers/customers_controller.rb:5`](../../../../../../app/controllers/customers_controller.rb#L5)
- REST `GET /customers/:id` · [`app/controllers/customers_controller.rb:9`](../../../../../../app/controllers/customers_controller.rb#L9)
- REST `GET /customers/:id/edit` · [`app/controllers/customers_controller.rb:17`](../../../../../../app/controllers/customers_controller.rb#L17)
- REST `GET /customers/new` · [`app/controllers/customers_controller.rb:13`](../../../../../../app/controllers/customers_controller.rb#L13)
- REST `PATCH /customers/:id` · [`app/controllers/customers_controller.rb:30`](../../../../../../app/controllers/customers_controller.rb#L30)
- REST `POST /customers` · [`app/controllers/customers_controller.rb:20`](../../../../../../app/controllers/customers_controller.rb#L20)
- REST `PUT /customers/:id` · [`app/controllers/customers_controller.rb:30`](../../../../../../app/controllers/customers_controller.rb#L30)
- Page `customers/edit.html.erb` · [`app/views/customers/edit.html.erb`](../../../../../../app/views/customers/edit.html.erb)
- Page `customers/index.html.erb` · [`app/views/customers/index.html.erb`](../../../../../../app/views/customers/index.html.erb)
- Page `customers/new.html.erb` · [`app/views/customers/new.html.erb`](../../../../../../app/views/customers/new.html.erb)
- Page `customers/show.html.erb` · [`app/views/customers/show.html.erb`](../../../../../../app/views/customers/show.html.erb)

## Uses

- [Rails models `app/models`](../models.md) · approximate · 1 relation of a part inside · [`app/controllers/customers_controller.rb:6`](../../../../../../app/controllers/customers_controller.rb#L6)
- [templates `app/views`](../views.md) · exact · 1 relation of a part inside · [`app/controllers/customers_controller.rb:5`](../../../../../../app/controllers/customers_controller.rb#L5)

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.rb:6`](../../../../../../config/routes.rb#L6)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__controllers__customers_Ucontroller_T2erb["Ruby file customers_controller.rb"]:::this
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  ruby_app___Aroot__app__views["templates views"]:::outside
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__customers_Ucontroller_T2erb
  ruby_app___Aroot__app__controllers__customers_Ucontroller_T2erb -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__controllers__customers_Ucontroller_T2erb --> ruby_app___Aroot__app__views
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
