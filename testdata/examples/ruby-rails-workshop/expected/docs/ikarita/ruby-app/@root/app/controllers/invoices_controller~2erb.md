---
type: Part
title: "Ruby file app/controllers/invoices_controller.rb"
description: "Makes the invoice of a repair and takes its payment."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails controllers `app/controllers`](../controllers.md) › Ruby file `app/controllers/invoices_controller.rb`

# Ruby file `app/controllers/invoices_controller.rb`

- Kind: Ruby file
- Code: [`app/controllers/invoices_controller.rb`](../../../../../../app/controllers/invoices_controller.rb)
- Base class: `ApplicationController`

## What it does

> Makes the invoice of a repair and takes its payment.

## Entry points and pages

- REST `GET /invoices` · [`app/controllers/invoices_controller.rb:5`](../../../../../../app/controllers/invoices_controller.rb#L5)
- REST `GET /invoices/:id` · [`app/controllers/invoices_controller.rb:9`](../../../../../../app/controllers/invoices_controller.rb#L9)
- REST `GET /invoices/:id/paid` · [`app/controllers/invoices_controller.rb:27`](../../../../../../app/controllers/invoices_controller.rb#L27)
- REST `POST /invoices/:id/pay` · [`app/controllers/invoices_controller.rb:19`](../../../../../../app/controllers/invoices_controller.rb#L19)
- REST `POST /repairs/:repair_id/invoice` · [`app/controllers/invoices_controller.rb:12`](../../../../../../app/controllers/invoices_controller.rb#L12)
- Page `invoices/index.html.erb` · [`app/views/invoices/index.html.erb`](../../../../../../app/views/invoices/index.html.erb)
- Page `invoices/show.html.erb` · [`app/views/invoices/show.html.erb`](../../../../../../app/views/invoices/show.html.erb)

## Uses

- [Rails mailers `app/mailers`](../mailers.md) · approximate · 1 relation of a part inside · [`app/controllers/invoices_controller.rb:15`](../../../../../../app/controllers/invoices_controller.rb#L15)
- [Rails models `app/models`](../models.md) · approximate · 2 relations of parts inside · [`app/controllers/invoices_controller.rb:6`](../../../../../../app/controllers/invoices_controller.rb#L6)
- [folder `app/services`](../services.md) · approximate · 1 relation of a part inside · [`app/controllers/invoices_controller.rb:20`](../../../../../../app/controllers/invoices_controller.rb#L20)
- [templates `app/views`](../views.md) · exact · 1 relation of a part inside · [`app/controllers/invoices_controller.rb:5`](../../../../../../app/controllers/invoices_controller.rb#L5)

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.rb:12`](../../../../../../config/routes.rb#L12)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__controllers__invoices_Ucontroller_T2erb["Ruby file invoices_controller.rb"]:::this
  ruby_app___Aroot__app__mailers["Rails mailers mailers"]:::outside
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  ruby_app___Aroot__app__services["folder services"]:::outside
  ruby_app___Aroot__app__views["templates views"]:::outside
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__invoices_Ucontroller_T2erb
  ruby_app___Aroot__app__controllers__invoices_Ucontroller_T2erb -.-> ruby_app___Aroot__app__mailers
  ruby_app___Aroot__app__controllers__invoices_Ucontroller_T2erb -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__controllers__invoices_Ucontroller_T2erb -.-> ruby_app___Aroot__app__services
  ruby_app___Aroot__app__controllers__invoices_Ucontroller_T2erb --> ruby_app___Aroot__app__views
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
