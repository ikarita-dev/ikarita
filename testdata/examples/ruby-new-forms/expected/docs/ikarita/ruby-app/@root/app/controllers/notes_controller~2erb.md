---
type: Part
title: "Ruby file app/controllers/notes_controller.rb"
description: "Gives the notes as JSON."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails controllers `app/controllers`](../controllers.md) › Ruby file `app/controllers/notes_controller.rb`

# Ruby file `app/controllers/notes_controller.rb`

- Kind: Ruby file
- Code: [`app/controllers/notes_controller.rb`](../../../../../../app/controllers/notes_controller.rb)

## What it does

> Gives the notes as JSON.

## Entry points and pages

- REST `DELETE /notes/:id` · [`app/controllers/notes_controller.rb:6`](../../../../../../app/controllers/notes_controller.rb#L6)
- REST `GET /notes` · [`app/controllers/notes_controller.rb:4`](../../../../../../app/controllers/notes_controller.rb#L4)

## Uses

- [Rails models `app/models`](../models.md) · approximate · 1 relation of a part inside · [`app/controllers/notes_controller.rb:4`](../../../../../../app/controllers/notes_controller.rb#L4)

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.rb:2`](../../../../../../config/routes.rb#L2)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__controllers__notes_Ucontroller_T2erb["Ruby file notes_controller.rb"]:::this
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__notes_Ucontroller_T2erb
  ruby_app___Aroot__app__controllers__notes_Ucontroller_T2erb -.-> ruby_app___Aroot__app__models
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
