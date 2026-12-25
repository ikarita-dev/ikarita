---
type: Part
title: "Ruby file app/controllers/pages_controller.rb"
description: "Shows the public pages of the clinic."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails controllers `app/controllers`](../controllers.md) › Ruby file `app/controllers/pages_controller.rb`

# Ruby file `app/controllers/pages_controller.rb`

- Kind: Ruby file
- Code: [`app/controllers/pages_controller.rb`](../../../../../../app/controllers/pages_controller.rb)
- Base class: `ApplicationController`

## What it does

> Shows the public pages of the clinic.

## Entry points and pages

- REST `GET /` · [`app/controllers/pages_controller.rb:3`](../../../../../../app/controllers/pages_controller.rb#L3)
- REST `GET /about` · [`app/controllers/pages_controller.rb:5`](../../../../../../app/controllers/pages_controller.rb#L5)
- REST `GET /…` · [`app/controllers/pages_controller.rb:2`](../../../../../../app/controllers/pages_controller.rb#L2)
- Page `pages/about.html.erb` · [`app/views/pages/about.html.erb`](../../../../../../app/views/pages/about.html.erb)
- Page `pages/home.html.erb` · [`app/views/pages/home.html.erb`](../../../../../../app/views/pages/home.html.erb)

## Uses

- [templates `app/views`](../views.md) · exact · 1 relation of a part inside · [`app/controllers/pages_controller.rb:3`](../../../../../../app/controllers/pages_controller.rb#L3)

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.rb:3`](../../../../../../config/routes.rb#L3)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__controllers__pages_Ucontroller_T2erb["Ruby file pages_controller.rb"]:::this
  ruby_app___Aroot__app__views["templates views"]:::outside
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__pages_Ucontroller_T2erb
  ruby_app___Aroot__app__controllers__pages_Ucontroller_T2erb --> ruby_app___Aroot__app__views
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
