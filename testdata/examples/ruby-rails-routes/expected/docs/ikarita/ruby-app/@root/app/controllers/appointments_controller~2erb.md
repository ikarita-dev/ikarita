---
type: Part
title: "Ruby file app/controllers/appointments_controller.rb"
description: "Books and confirms the appointments of a patient."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails controllers `app/controllers`](../controllers.md) › Ruby file `app/controllers/appointments_controller.rb`

# Ruby file `app/controllers/appointments_controller.rb`

- Kind: Ruby file
- Code: [`app/controllers/appointments_controller.rb`](../../../../../../app/controllers/appointments_controller.rb)
- Base class: `ApplicationController`

## What it does

> Books and confirms the appointments of a patient.

## Entry points and pages

- REST `GET /patients/:patient_id/appointments` · [`app/controllers/appointments_controller.rb:3`](../../../../../../app/controllers/appointments_controller.rb#L3)
- REST `GET /patients/:patient_id/appointments/:id` · [`app/controllers/appointments_controller.rb:5`](../../../../../../app/controllers/appointments_controller.rb#L5)
- REST `GET /patients/:patient_id/appointments/calendar` · [`app/controllers/appointments_controller.rb:13`](../../../../../../app/controllers/appointments_controller.rb#L13)
- REST `POST /patients/:patient_id/appointments` · [`app/controllers/appointments_controller.rb:7`](../../../../../../app/controllers/appointments_controller.rb#L7)
- REST `POST /patients/:patient_id/appointments/:id/confirm` · [`app/controllers/appointments_controller.rb:11`](../../../../../../app/controllers/appointments_controller.rb#L11)
- Page `appointments/index.json.jbuilder` · [`app/views/appointments/index.json.jbuilder`](../../../../../../app/views/appointments/index.json.jbuilder)

## Uses

- [Rails mailers `app/mailers`](../mailers.md) · approximate · 1 relation of a part inside · [`app/controllers/appointments_controller.rb:8`](../../../../../../app/controllers/appointments_controller.rb#L8)
- [Rails models `app/models`](../models.md) · approximate · 1 relation of a part inside · [`app/controllers/appointments_controller.rb:8`](../../../../../../app/controllers/appointments_controller.rb#L8)
- [templates `app/views`](../views.md) · exact · 1 relation of a part inside · [`app/controllers/appointments_controller.rb:3`](../../../../../../app/controllers/appointments_controller.rb#L3)

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.rb:13`](../../../../../../config/routes.rb#L13)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__controllers__appointments_Ucontroller_T2erb["Ruby file appointments_controller.rb"]:::this
  ruby_app___Aroot__app__mailers["Rails mailers mailers"]:::outside
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  ruby_app___Aroot__app__views["templates views"]:::outside
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__appointments_Ucontroller_T2erb
  ruby_app___Aroot__app__controllers__appointments_Ucontroller_T2erb -.-> ruby_app___Aroot__app__mailers
  ruby_app___Aroot__app__controllers__appointments_Ucontroller_T2erb -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__controllers__appointments_Ucontroller_T2erb --> ruby_app___Aroot__app__views
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
