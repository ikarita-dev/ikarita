---
type: Part
title: "Ruby file app/services/billing/refund.rb"
description: "Gives the money back through Stripe."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Rails app `.`](../../../../@root.md) › [folder `app`](../../../app.md) › [folder `app/services`](../../services.md) › [folder `app/services/billing`](../billing.md) › Ruby file `app/services/billing/refund.rb`

# Ruby file `app/services/billing/refund.rb`

- Kind: Ruby file
- Code: [`app/services/billing/refund.rb`](../../../../../../../app/services/billing/refund.rb)

## What it does

> Gives the money back through Stripe.

## Entry points and pages

None.

## Uses

- [Rails models `app/models`](../../models.md) · approximate · 1 relation of a part inside · [`app/services/billing/refund.rb:10`](../../../../../../../app/services/billing/refund.rb#L10)
- [payment service `Stripe`](../../../../../outside-service/service-stripe.md) · exact · package `stripe` · [`app/services/billing/refund.rb:9`](../../../../../../../app/services/billing/refund.rb#L9)

## Used by

- [Rails controllers `app/controllers`](../../controllers.md) · approximate · 1 relation of a part inside · [`app/controllers/orders_controller.rb:8`](../../../../../../../app/controllers/orders_controller.rb#L8)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__services__billing__refund_T2erb["Ruby file refund.rb"]:::this
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  ruby_app___Aroot__app__services__billing__refund_T2erb -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__services__billing__refund_T2erb --> outside_service__service_stripe
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__services__billing__refund_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
