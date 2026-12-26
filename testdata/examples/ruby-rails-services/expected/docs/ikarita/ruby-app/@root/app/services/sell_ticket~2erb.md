---
type: Part
title: "Ruby file app/services/sell_ticket.rb"
description: "Takes the money for a ticket."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/services`](../services.md) › Ruby file `app/services/sell_ticket.rb`

# Ruby file `app/services/sell_ticket.rb`

- Kind: Ruby file
- Code: [`app/services/sell_ticket.rb`](../../../../../../app/services/sell_ticket.rb)

## What it does

> Takes the money for a ticket.

## Entry points and pages

None.

## Uses

- [payment service `Stripe`](../../../../outside-service/service-stripe.md) · exact · package `stripe` · [`app/services/sell_ticket.rb:6`](../../../../../../app/services/sell_ticket.rb#L6)

## Used by

- [Rails controllers `app/controllers`](../controllers.md) · approximate · 1 relation of a part inside · [`app/controllers/concerts_controller.rb:12`](../../../../../../app/controllers/concerts_controller.rb#L12)

## Addresses to check

- `/concerts`

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__services__sell_Uticket_T2erb["Ruby file sell_ticket.rb"]:::this
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  ruby_app___Aroot__app__services__sell_Uticket_T2erb --> outside_service__service_stripe
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__services__sell_Uticket_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
