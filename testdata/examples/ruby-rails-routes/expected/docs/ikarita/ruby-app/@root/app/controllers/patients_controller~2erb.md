---
type: Part
title: "Ruby file app/controllers/patients_controller.rb"
description: "Lists, shows and changes the patients."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails controllers `app/controllers`](../controllers.md) › Ruby file `app/controllers/patients_controller.rb`

# Ruby file `app/controllers/patients_controller.rb`

- Kind: Ruby file
- Code: [`app/controllers/patients_controller.rb`](../../../../../../app/controllers/patients_controller.rb)
- Base class: `ApplicationController`

## What it does

> Lists, shows and changes the patients.

## Entry points and pages

- REST `DELETE /patients/:id` · [`app/controllers/patients_controller.rb:19`](../../../../../../app/controllers/patients_controller.rb#L19)
- REST `GET /patients` · [`app/controllers/patients_controller.rb:3`](../../../../../../app/controllers/patients_controller.rb#L3)
- REST `GET /patients/:id` · [`app/controllers/patients_controller.rb:7`](../../../../../../app/controllers/patients_controller.rb#L7)
- REST `GET /patients/:id/edit` · [`app/controllers/patients_controller.rb:15`](../../../../../../app/controllers/patients_controller.rb#L15)
- REST `GET /patients/new` · [`app/controllers/patients_controller.rb:11`](../../../../../../app/controllers/patients_controller.rb#L11)
- REST `PATCH /patients/:id` · [`app/controllers/patients_controller.rb:17`](../../../../../../app/controllers/patients_controller.rb#L17)
- REST `POST /patients` · [`app/controllers/patients_controller.rb:13`](../../../../../../app/controllers/patients_controller.rb#L13)
- REST `PUT /patients/:id` · [`app/controllers/patients_controller.rb:17`](../../../../../../app/controllers/patients_controller.rb#L17)
- Page `patients/edit.html.erb` · [`app/views/patients/edit.html.erb`](../../../../../../app/views/patients/edit.html.erb)
- Page `patients/index.html.erb` · [`app/views/patients/index.html.erb`](../../../../../../app/views/patients/index.html.erb)
- Page `patients/show.html.erb` · [`app/views/patients/show.html.erb`](../../../../../../app/views/patients/show.html.erb)

## Uses

- [Rails models `app/models`](../models.md) · approximate · 1 relation of a part inside · [`app/controllers/patients_controller.rb:4`](../../../../../../app/controllers/patients_controller.rb#L4)
- [templates `app/views`](../views.md) · exact · 1 relation of a part inside · [`app/controllers/patients_controller.rb:3`](../../../../../../app/controllers/patients_controller.rb#L3)

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.rb:12`](../../../../../../config/routes.rb#L12)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__controllers__patients_Ucontroller_T2erb["Ruby file patients_controller.rb"]:::this
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  ruby_app___Aroot__app__views["templates views"]:::outside
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__patients_Ucontroller_T2erb
  ruby_app___Aroot__app__controllers__patients_Ucontroller_T2erb -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__controllers__patients_Ucontroller_T2erb --> ruby_app___Aroot__app__views
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
