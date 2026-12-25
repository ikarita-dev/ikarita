---
type: Part
title: "Ruby file app/controllers/plants_controller.rb"
description: "Shows the plants of the greenhouse."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails controllers `app/controllers`](../controllers.md) › Ruby file `app/controllers/plants_controller.rb`

# Ruby file `app/controllers/plants_controller.rb`

- Kind: Ruby file
- Code: [`app/controllers/plants_controller.rb`](../../../../../../app/controllers/plants_controller.rb)
- Base class: `ApplicationController`

## What it does

> Shows the plants of the greenhouse.

## Entry points and pages

- REST `GET /plants` · [`app/controllers/plants_controller.rb:3`](../../../../../../app/controllers/plants_controller.rb#L3)
- REST `GET /plants/:id` · [`app/controllers/plants_controller.rb:7`](../../../../../../app/controllers/plants_controller.rb#L7)

## Uses

- [Rails models `app/models`](../models.md) · approximate · 1 relation of a part inside · [`app/controllers/plants_controller.rb:4`](../../../../../../app/controllers/plants_controller.rb#L4)

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.rb:2`](../../../../../../config/routes.rb#L2)
- [browser code `app/javascript`](../javascript.md) · approximate · 1 relation of a part inside · [`app/javascript/controllers/reading_controller.js:8`](../../../../../../app/javascript/controllers/reading_controller.js#L8)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__javascript["browser code javascript"]:::outside
  ruby_app___Aroot__app__controllers__plants_Ucontroller_T2erb["Ruby file plants_controller.rb"]:::this
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__plants_Ucontroller_T2erb
  ruby_app___Aroot__app__javascript -.-> ruby_app___Aroot__app__controllers__plants_Ucontroller_T2erb
  ruby_app___Aroot__app__controllers__plants_Ucontroller_T2erb -.-> ruby_app___Aroot__app__models
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
