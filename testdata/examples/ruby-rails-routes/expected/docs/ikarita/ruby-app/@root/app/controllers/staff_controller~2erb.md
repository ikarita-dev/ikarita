---
type: Part
title: "Ruby file app/controllers/staff_controller.rb"
description: "Shows the staff and the profile of the person who signed in."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails controllers `app/controllers`](../controllers.md) › Ruby file `app/controllers/staff_controller.rb`

# Ruby file `app/controllers/staff_controller.rb`

- Kind: Ruby file
- Code: [`app/controllers/staff_controller.rb`](../../../../../../app/controllers/staff_controller.rb)
- Base class: `ApplicationController`

## What it does

> Shows the staff and the profile of the person who signed in.

## Entry points and pages

- REST `GET /profile` · [`app/controllers/staff_controller.rb:5`](../../../../../../app/controllers/staff_controller.rb#L5)
- REST `GET /staff` · [`app/controllers/staff_controller.rb:3`](../../../../../../app/controllers/staff_controller.rb#L3)
- REST `PATCH /profile` · [`app/controllers/staff_controller.rb:7`](../../../../../../app/controllers/staff_controller.rb#L7)
- REST `PUT /profile` · [`app/controllers/staff_controller.rb:7`](../../../../../../app/controllers/staff_controller.rb#L7)

## Uses

None.

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.rb:21`](../../../../../../config/routes.rb#L21)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__controllers__staff_Ucontroller_T2erb["Ruby file staff_controller.rb"]:::this
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__staff_Ucontroller_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
