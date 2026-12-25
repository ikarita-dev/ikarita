---
type: Part
title: "Ruby file app/controllers/api/v1/visits_controller.rb"
description: "Gives the visits as JSON to the mobile app."
x-ikarita-format: "1"
---

[Map](../../../../../../README.md) › [Rails app `.`](../../../../../@root.md) › [folder `app`](../../../../app.md) › [Rails controllers `app/controllers`](../../../controllers.md) › [folder `app/controllers/api`](../../api.md) › [folder `app/controllers/api/v1`](../v1.md) › Ruby file `app/controllers/api/v1/visits_controller.rb`

# Ruby file `app/controllers/api/v1/visits_controller.rb`

- Kind: Ruby file
- Code: [`app/controllers/api/v1/visits_controller.rb`](../../../../../../../../app/controllers/api/v1/visits_controller.rb)
- Base class: `ApplicationController`

## What it does

> Gives the visits as JSON to the mobile app.

## Entry points and pages

- REST `GET /api/v1/visits` · [`app/controllers/api/v1/visits_controller.rb:5`](../../../../../../../../app/controllers/api/v1/visits_controller.rb#L5)
- REST `GET /api/v1/visits/:id` · [`app/controllers/api/v1/visits_controller.rb:7`](../../../../../../../../app/controllers/api/v1/visits_controller.rb#L7)

## Uses

None.

## Used by

- [settings `config`](../../../../config.md) · exact · 1 relation of a part inside · [`config/routes/api.rb:3`](../../../../../../../../config/routes/api.rb#L3)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__controllers__api__v1__visits_Ucontroller_T2erb["Ruby file visits_controller.rb"]:::this
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__api__v1__visits_Ucontroller_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
