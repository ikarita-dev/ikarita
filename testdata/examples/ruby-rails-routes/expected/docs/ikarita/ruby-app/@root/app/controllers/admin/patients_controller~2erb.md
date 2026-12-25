---
type: Part
title: "Ruby file app/controllers/admin/patients_controller.rb"
description: "Lists all patients for an administrator."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Rails app `.`](../../../../@root.md) › [folder `app`](../../../app.md) › [Rails controllers `app/controllers`](../../controllers.md) › [folder `app/controllers/admin`](../admin.md) › Ruby file `app/controllers/admin/patients_controller.rb`

# Ruby file `app/controllers/admin/patients_controller.rb`

- Kind: Ruby file
- Code: [`app/controllers/admin/patients_controller.rb`](../../../../../../../app/controllers/admin/patients_controller.rb)
- Base class: `ApplicationController`

## What it does

> Lists all patients for an administrator.

## Entry points and pages

- REST `GET /admin/people` · [`app/controllers/admin/patients_controller.rb:4`](../../../../../../../app/controllers/admin/patients_controller.rb#L4)

## Uses

None.

## Used by

- [settings `config`](../../../config.md) · exact · 1 relation of a part inside · [`config/routes.rb:26`](../../../../../../../config/routes.rb#L26)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__controllers__admin__patients_Ucontroller_T2erb["Ruby file patients_controller.rb"]:::this
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__admin__patients_Ucontroller_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
