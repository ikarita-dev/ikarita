---
type: Part
title: "Ruby file app/controllers/concerts_controller.rb"
description: "The concerts: the list and one concert."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails controllers `app/controllers`](../controllers.md) › Ruby file `app/controllers/concerts_controller.rb`

# Ruby file `app/controllers/concerts_controller.rb`

- Kind: Ruby file
- Code: [`app/controllers/concerts_controller.rb`](../../../../../../app/controllers/concerts_controller.rb)
- Base class: `ApplicationController`

## What it does

> The concerts: the list and one concert.

## Entry points and pages

- REST `GET /` · [`app/controllers/concerts_controller.rb:3`](../../../../../../app/controllers/concerts_controller.rb#L3)
- REST `GET /concerts` · [`app/controllers/concerts_controller.rb:3`](../../../../../../app/controllers/concerts_controller.rb#L3)
- REST `GET /concerts/:id` · [`app/controllers/concerts_controller.rb:7`](../../../../../../app/controllers/concerts_controller.rb#L7)
- Page `concerts/index.html.erb` · [`app/views/concerts/index.html.erb`](../../../../../../app/views/concerts/index.html.erb)
- Page `concerts/show.html.erb` · [`app/views/concerts/show.html.erb`](../../../../../../app/views/concerts/show.html.erb)

## Uses

- [Rails models `app/models`](../models.md) · approximate · 1 relation of a part inside · [`app/controllers/concerts_controller.rb:4`](../../../../../../app/controllers/concerts_controller.rb#L4)
- [templates `app/views`](../views.md) · exact · 1 relation of a part inside · [`app/controllers/concerts_controller.rb:3`](../../../../../../app/controllers/concerts_controller.rb#L3)

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.rb:3`](../../../../../../config/routes.rb#L3)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__controllers__concerts_Ucontroller_T2erb["Ruby file concerts_controller.rb"]:::this
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  ruby_app___Aroot__app__views["templates views"]:::outside
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__concerts_Ucontroller_T2erb
  ruby_app___Aroot__app__controllers__concerts_Ucontroller_T2erb -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__controllers__concerts_Ucontroller_T2erb --> ruby_app___Aroot__app__views
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
