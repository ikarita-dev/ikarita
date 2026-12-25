---
type: Part
title: "Ruby file app/controllers/payments_controller.rb"
description: "Receives the events of the payment service."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails controllers `app/controllers`](../controllers.md) › Ruby file `app/controllers/payments_controller.rb`

# Ruby file `app/controllers/payments_controller.rb`

- Kind: Ruby file
- Code: [`app/controllers/payments_controller.rb`](../../../../../../app/controllers/payments_controller.rb)
- Base class: `ApplicationController`

## What it does

> Receives the events of the payment service.

## Entry points and pages

- REST `POST /webhooks/payments` · [`app/controllers/payments_controller.rb:3`](../../../../../../app/controllers/payments_controller.rb#L3)
- REST `PUT /webhooks/payments` · [`app/controllers/payments_controller.rb:3`](../../../../../../app/controllers/payments_controller.rb#L3)

## Uses

None.

## Used by

- [settings `config`](../../config.md) · exact · 1 relation of a part inside · [`config/routes.rb:29`](../../../../../../config/routes.rb#L29)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::outside
  ruby_app___Aroot__app__controllers__payments_Ucontroller_T2erb["Ruby file payments_controller.rb"]:::this
  ruby_app___Aroot__config --> ruby_app___Aroot__app__controllers__payments_Ucontroller_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
