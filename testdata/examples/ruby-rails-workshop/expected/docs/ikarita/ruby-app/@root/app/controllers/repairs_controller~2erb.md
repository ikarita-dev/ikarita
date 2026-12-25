---
type: Part
title: "Ruby file app/controllers/repairs_controller.rb"
description: "Follows a repair from the counter to the day when the bike is ready."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails controllers `app/controllers`](../controllers.md) › Ruby file `app/controllers/repairs_controller.rb`

# Ruby file `app/controllers/repairs_controller.rb`

- Kind: Ruby file
- Code: [`app/controllers/repairs_controller.rb`](../../../../../../app/controllers/repairs_controller.rb)
- Base class: `ApplicationController`

## What it does

> Follows a repair from the counter to the day when the bike is ready.

## Entry points and pages

- REST `GET /` · [`app/controllers/repairs_controller.rb:5`](../../../../../../app/controllers/repairs_controller.rb#L5)
- REST `GET /repairs` · [`app/controllers/repairs_controller.rb:5`](../../../../../../app/controllers/repairs_controller.rb#L5)
- REST `GET /repairs/:id` · [`app/controllers/repairs_controller.rb:9`](../../../../../../app/controllers/repairs_controller.rb#L9)
- REST `GET /repairs/:id/edit` · [`app/controllers/repairs_controller.rb:16`](../../../../../../app/controllers/repairs_controller.rb#L16)
- REST `GET /repairs/new` · [`app/controllers/repairs_controller.rb:12`](../../../../../../app/controllers/repairs_controller.rb#L12)
- REST `PATCH /repairs/:id` · [`app/controllers/repairs_controller.rb:29`](../../../../../../app/controllers/repairs_controller.rb#L29)
- REST `PATCH /repairs/:id/collect` · [`app/controllers/repairs_controller.rb:43`](../../../../../../app/controllers/repairs_controller.rb#L43)
- REST `PATCH /repairs/:id/finish` · [`app/controllers/repairs_controller.rb:37`](../../../../../../app/controllers/repairs_controller.rb#L37)
- REST `POST /repairs` · [`app/controllers/repairs_controller.rb:19`](../../../../../../app/controllers/repairs_controller.rb#L19)
- REST `PUT /repairs/:id` · [`app/controllers/repairs_controller.rb:29`](../../../../../../app/controllers/repairs_controller.rb#L29)
- Page `repairs/edit.html.erb` · [`app/views/repairs/edit.html.erb`](../../../../../../app/views/repairs/edit.html.erb)
- Page `repairs/index.html.erb` · [`app/views/repairs/index.html.erb`](../../../../../../app/views/repairs/index.html.erb)
- Page `repairs/new.html.erb` · [`app/views/repairs/new.html.erb`](../../../../../../app/views/repairs/new.html.erb)
- Page `repairs/show.html.erb` · [`app/views/repairs/show.html.erb`](../../../../../../app/views/repairs/show.html.erb)

## Uses

- [Rails mailers `app/mailers`](../mailers.md) · approximate · 1 relation of a part inside · [`app/controllers/repairs_controller.rb:39`](../../../../../../app/controllers/repairs_controller.rb#L39)
- [Rails models `app/models`](../models.md) · approximate · 1 relation of a part inside · [`app/controllers/repairs_controller.rb:6`](../../../../../../app/controllers/repairs_controller.rb#L6)
- [templates `app/views`](../views.md) · exact · 1 relation of a part inside · [`app/controllers/repairs_controller.rb:5`](../../../../../../app/controllers/repairs_controller.rb#L5)

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.rb:2`](../../../../../../config/routes.rb#L2)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__controllers__repairs_Ucontroller_T2erb["Ruby file repairs_controller.rb"]:::this
  ruby_app___Aroot__app__mailers["Rails mailers mailers"]:::outside
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  ruby_app___Aroot__app__views["templates views"]:::outside
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__repairs_Ucontroller_T2erb
  ruby_app___Aroot__app__controllers__repairs_Ucontroller_T2erb -.-> ruby_app___Aroot__app__mailers
  ruby_app___Aroot__app__controllers__repairs_Ucontroller_T2erb -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__controllers__repairs_Ucontroller_T2erb --> ruby_app___Aroot__app__views
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
