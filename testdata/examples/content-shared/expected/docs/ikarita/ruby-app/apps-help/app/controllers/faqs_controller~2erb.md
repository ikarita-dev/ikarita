---
type: Part
title: "Ruby file apps/help/app/controllers/faqs_controller.rb"
description: "Shows the questions and their answers."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `apps/help`](../../../apps-help.md) › [folder `apps/help/app`](../../app.md) › [Rails controllers `apps/help/app/controllers`](../controllers.md) › Ruby file `apps/help/app/controllers/faqs_controller.rb`

# Ruby file `apps/help/app/controllers/faqs_controller.rb`

- Kind: Ruby file
- Code: [`apps/help/app/controllers/faqs_controller.rb`](../../../../../../apps/help/app/controllers/faqs_controller.rb)

## What it does

> Shows the questions and their answers.

## Entry points and pages

- REST `GET /faqs` · [`apps/help/app/controllers/faqs_controller.rb:3`](../../../../../../apps/help/app/controllers/faqs_controller.rb#L3)

## Uses

- [Rails models `apps/help/app/models`](../models.md) · approximate · 1 relation of a part inside · [`apps/help/app/controllers/faqs_controller.rb:4`](../../../../../../apps/help/app/controllers/faqs_controller.rb#L4)

## Used by

- [settings `apps/help/config`](../../config.md) · exact · 1 relation of a part inside · [`apps/help/config/routes.rb:2`](../../../../../../apps/help/config/routes.rb#L2)

## Neighbours

```mermaid
flowchart TB
  ruby_app__apps_help__config["settings config"]:::outside
  ruby_app__apps_help__app__controllers__faqs_Ucontroller_T2erb["Ruby file faqs_controller.rb"]:::this
  ruby_app__apps_help__app__models["Rails models models"]:::outside
  ruby_app__apps_help__config --> ruby_app__apps_help__app__controllers__faqs_Ucontroller_T2erb
  ruby_app__apps_help__app__controllers__faqs_Ucontroller_T2erb -.-> ruby_app__apps_help__app__models
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
