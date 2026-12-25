---
type: Part
title: "Ruby file app/controllers/admin/dashboard_controller.rb"
description: "Shows the numbers of the clinic to an administrator."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Rails app `.`](../../../../@root.md) › [folder `app`](../../../app.md) › [Rails controllers `app/controllers`](../../controllers.md) › [folder `app/controllers/admin`](../admin.md) › Ruby file `app/controllers/admin/dashboard_controller.rb`

# Ruby file `app/controllers/admin/dashboard_controller.rb`

- Kind: Ruby file
- Code: [`app/controllers/admin/dashboard_controller.rb`](../../../../../../../app/controllers/admin/dashboard_controller.rb)
- Base class: `ApplicationController`

## What it does

> Shows the numbers of the clinic to an administrator.

## Entry points and pages

- REST `GET /admin` · [`app/controllers/admin/dashboard_controller.rb:4`](../../../../../../../app/controllers/admin/dashboard_controller.rb#L4)

## Uses

None.

## Used by

- [settings `config`](../../../config.md) · exact · 1 relation of a part inside · [`config/routes.rb:25`](../../../../../../../config/routes.rb#L25)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__controllers__admin__dashboard_Ucontroller_T2erb["Ruby file dashboard_controller.rb"]:::this
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__admin__dashboard_Ucontroller_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
