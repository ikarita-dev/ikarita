---
type: Part
title: "Ruby file app/controllers/parts_controller.rb"
description: "Keeps the stock: the parts, their prices and how many are left."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails controllers `app/controllers`](../controllers.md) › Ruby file `app/controllers/parts_controller.rb`

# Ruby file `app/controllers/parts_controller.rb`

- Kind: Ruby file
- Code: [`app/controllers/parts_controller.rb`](../../../../../../app/controllers/parts_controller.rb)
- Base class: `ApplicationController`

## What it does

> Keeps the stock: the parts, their prices and how many are left.

## Entry points and pages

- REST `GET /parts` · [`app/controllers/parts_controller.rb:5`](../../../../../../app/controllers/parts_controller.rb#L5)
- REST `GET /parts/:id/edit` · [`app/controllers/parts_controller.rb:13`](../../../../../../app/controllers/parts_controller.rb#L13)
- REST `GET /parts/new` · [`app/controllers/parts_controller.rb:9`](../../../../../../app/controllers/parts_controller.rb#L9)
- REST `PATCH /parts/:id` · [`app/controllers/parts_controller.rb:26`](../../../../../../app/controllers/parts_controller.rb#L26)
- REST `POST /parts` · [`app/controllers/parts_controller.rb:16`](../../../../../../app/controllers/parts_controller.rb#L16)
- REST `PUT /parts/:id` · [`app/controllers/parts_controller.rb:26`](../../../../../../app/controllers/parts_controller.rb#L26)
- Page `parts/edit.html.erb` · [`app/views/parts/edit.html.erb`](../../../../../../app/views/parts/edit.html.erb)
- Page `parts/index.html.erb` · [`app/views/parts/index.html.erb`](../../../../../../app/views/parts/index.html.erb)
- Page `parts/new.html.erb` · [`app/views/parts/new.html.erb`](../../../../../../app/views/parts/new.html.erb)

## Uses

- [Rails models `app/models`](../models.md) · approximate · 1 relation of a part inside · [`app/controllers/parts_controller.rb:6`](../../../../../../app/controllers/parts_controller.rb#L6)
- [templates `app/views`](../views.md) · exact · 1 relation of a part inside · [`app/controllers/parts_controller.rb:5`](../../../../../../app/controllers/parts_controller.rb#L5)

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.rb:16`](../../../../../../config/routes.rb#L16)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__controllers__parts_Ucontroller_T2erb["Ruby file parts_controller.rb"]:::this
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  ruby_app___Aroot__app__views["templates views"]:::outside
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__parts_Ucontroller_T2erb
  ruby_app___Aroot__app__controllers__parts_Ucontroller_T2erb -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__controllers__parts_Ucontroller_T2erb --> ruby_app___Aroot__app__views
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
