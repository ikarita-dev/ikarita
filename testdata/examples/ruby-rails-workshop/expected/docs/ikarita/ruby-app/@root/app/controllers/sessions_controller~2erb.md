---
type: Part
title: "Ruby file app/controllers/sessions_controller.rb"
description: "Signs a mechanic in and out."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails controllers `app/controllers`](../controllers.md) › Ruby file `app/controllers/sessions_controller.rb`

# Ruby file `app/controllers/sessions_controller.rb`

- Kind: Ruby file
- Code: [`app/controllers/sessions_controller.rb`](../../../../../../app/controllers/sessions_controller.rb)
- Base class: `ApplicationController`

## What it does

> Signs a mechanic in and out.

## Entry points and pages

- REST `DELETE /session` · [`app/controllers/sessions_controller.rb:22`](../../../../../../app/controllers/sessions_controller.rb#L22)
- REST `GET /session/new` · [`app/controllers/sessions_controller.rb:6`](../../../../../../app/controllers/sessions_controller.rb#L6)
- REST `POST /session` · [`app/controllers/sessions_controller.rb:9`](../../../../../../app/controllers/sessions_controller.rb#L9)
- Page `sessions/new.html.erb` · [`app/views/sessions/new.html.erb`](../../../../../../app/views/sessions/new.html.erb)

## Uses

- [Rails models `app/models`](../models.md) · approximate · 1 relation of a part inside · [`app/controllers/sessions_controller.rb:10`](../../../../../../app/controllers/sessions_controller.rb#L10)
- [templates `app/views`](../views.md) · exact · 1 relation of a part inside · [`app/controllers/sessions_controller.rb:6`](../../../../../../app/controllers/sessions_controller.rb#L6)

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.rb:4`](../../../../../../config/routes.rb#L4)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__controllers__sessions_Ucontroller_T2erb["Ruby file sessions_controller.rb"]:::this
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  ruby_app___Aroot__app__views["templates views"]:::outside
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__sessions_Ucontroller_T2erb
  ruby_app___Aroot__app__controllers__sessions_Ucontroller_T2erb -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__controllers__sessions_Ucontroller_T2erb --> ruby_app___Aroot__app__views
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
