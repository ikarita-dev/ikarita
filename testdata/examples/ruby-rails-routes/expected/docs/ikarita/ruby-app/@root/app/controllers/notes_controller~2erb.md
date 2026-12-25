---
type: Part
title: "Ruby file app/controllers/notes_controller.rb"
description: "Keeps the notes that the staff write about a patient."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails controllers `app/controllers`](../controllers.md) › Ruby file `app/controllers/notes_controller.rb`

# Ruby file `app/controllers/notes_controller.rb`

- Kind: Ruby file
- Code: [`app/controllers/notes_controller.rb`](../../../../../../app/controllers/notes_controller.rb)
- Base class: `ApplicationController`

## What it does

> Keeps the notes that the staff write about a patient.

## Entry points and pages

- REST `DELETE /notes/:id` · [`app/controllers/notes_controller.rb:7`](../../../../../../app/controllers/notes_controller.rb#L7)
- REST `GET /notes/:id` · [`app/controllers/notes_controller.rb:5`](../../../../../../app/controllers/notes_controller.rb#L5)
- REST `GET /patients/:patient_id/notes` · [`app/controllers/notes_controller.rb:3`](../../../../../../app/controllers/notes_controller.rb#L3)

## Uses

None.

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.rb:19`](../../../../../../config/routes.rb#L19)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__controllers__notes_Ucontroller_T2erb["Ruby file notes_controller.rb"]:::this
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__notes_Ucontroller_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
