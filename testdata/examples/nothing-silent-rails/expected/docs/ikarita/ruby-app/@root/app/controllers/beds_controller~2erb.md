---
type: Part
title: "Ruby file app/controllers/beds_controller.rb"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails controllers `app/controllers`](../controllers.md) › Ruby file `app/controllers/beds_controller.rb`

# Ruby file `app/controllers/beds_controller.rb`

- Kind: Ruby file
- Code: [`app/controllers/beds_controller.rb`](../../../../../../app/controllers/beds_controller.rb)
- Base class: `ApplicationController`

## What it does

No description yet.

## Entry points and pages

- REST `GET /beds` · [`app/controllers/beds_controller.rb:2`](../../../../../../app/controllers/beds_controller.rb#L2)

## Uses

- [Rails models `app/models`](../models.md) · approximate · 1 relation of a part inside · [`app/controllers/beds_controller.rb:3`](../../../../../../app/controllers/beds_controller.rb#L3)

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.rb:2`](../../../../../../config/routes.rb#L2)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__controllers__beds_Ucontroller_T2erb["Ruby file beds_controller.rb"]:::this
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__beds_Ucontroller_T2erb
  ruby_app___Aroot__app__controllers__beds_Ucontroller_T2erb -.-> ruby_app___Aroot__app__models
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
