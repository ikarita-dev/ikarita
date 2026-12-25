---
type: Part
title: "Ruby file app/controllers/faqs_controller.rb"
description: "Shows the questions and their answers."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails controllers `app/controllers`](../controllers.md) › Ruby file `app/controllers/faqs_controller.rb`

# Ruby file `app/controllers/faqs_controller.rb`

- Kind: Ruby file
- Code: [`app/controllers/faqs_controller.rb`](../../../../../../app/controllers/faqs_controller.rb)

## What it does

> Shows the questions and their answers.

## Entry points and pages

- REST `GET /faqs` · [`app/controllers/faqs_controller.rb:3`](../../../../../../app/controllers/faqs_controller.rb#L3)

## Uses

- [Rails models `app/models`](../models.md) · approximate · 1 relation of a part inside · [`app/controllers/faqs_controller.rb:4`](../../../../../../app/controllers/faqs_controller.rb#L4)

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.rb:2`](../../../../../../config/routes.rb#L2)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__controllers__faqs_Ucontroller_T2erb["Ruby file faqs_controller.rb"]:::this
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__faqs_Ucontroller_T2erb
  ruby_app___Aroot__app__controllers__faqs_Ucontroller_T2erb -.-> ruby_app___Aroot__app__models
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
