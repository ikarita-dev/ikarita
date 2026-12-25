---
type: Part
title: "Ruby file app/controllers/api/readings_controller.rb"
description: "Takes the readings of the sensors."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Rails app `.`](../../../../@root.md) › [folder `app`](../../../app.md) › [Rails controllers `app/controllers`](../../controllers.md) › [folder `app/controllers/api`](../api.md) › Ruby file `app/controllers/api/readings_controller.rb`

# Ruby file `app/controllers/api/readings_controller.rb`

- Kind: Ruby file
- Code: [`app/controllers/api/readings_controller.rb`](../../../../../../../app/controllers/api/readings_controller.rb)
- Base class: `ApplicationController`

## What it does

> Takes the readings of the sensors.

## Entry points and pages

- REST `POST /api/readings` · [`app/controllers/api/readings_controller.rb:4`](../../../../../../../app/controllers/api/readings_controller.rb#L4)

## Uses

- [Rails models `app/models`](../../models.md) · approximate · 1 relation of a part inside · [`app/controllers/api/readings_controller.rb:5`](../../../../../../../app/controllers/api/readings_controller.rb#L5)

## Used by

- [settings `config`](../../../config.md) · exact · 1 relation of a part inside · [`config/routes.rb:4`](../../../../../../../config/routes.rb#L4)
- [browser code `app/javascript`](../../javascript.md) · approximate · 1 relation of a part inside · [`app/javascript/controllers/reading_controller.js:4`](../../../../../../../app/javascript/controllers/reading_controller.js#L4)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__javascript["browser code javascript"]:::outside
  ruby_app___Aroot__app__controllers__api__readings_Ucontroller_T2erb["Ruby file readings_controller.rb"]:::this
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__api__readings_Ucontroller_T2erb
  ruby_app___Aroot__app__javascript -.-> ruby_app___Aroot__app__controllers__api__readings_Ucontroller_T2erb
  ruby_app___Aroot__app__controllers__api__readings_Ucontroller_T2erb -.-> ruby_app___Aroot__app__models
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
