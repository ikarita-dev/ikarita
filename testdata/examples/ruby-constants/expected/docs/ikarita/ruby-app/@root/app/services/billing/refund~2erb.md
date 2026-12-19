---
type: Part
title: "Ruby file app/services/billing/refund.rb"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Rails app `.`](../../../../@root.md) › [folder `app`](../../../app.md) › [folder `app/services`](../../services.md) › [folder `app/services/billing`](../billing.md) › Ruby file `app/services/billing/refund.rb`

# Ruby file `app/services/billing/refund.rb`

- Kind: Ruby file
- Code: [`app/services/billing/refund.rb`](../../../../../../../app/services/billing/refund.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [Ruby file `app/services/billing/order.rb`](order~2erb.md) · approximate · constant `Order` · [`app/services/billing/refund.rb:6`](../../../../../../../app/services/billing/refund.rb#L6)
- [Rails models `app/models`](../../models.md) · approximate · 1 relation of a part inside · [`app/services/billing/refund.rb:7`](../../../../../../../app/services/billing/refund.rb#L7)
- [payment service `Stripe`](../../../../../outside-service/service-stripe.md) · exact · package `stripe` · [`app/services/billing/refund.rb:8`](../../../../../../../app/services/billing/refund.rb#L8)

## Used by

- [Ruby file `app/services/billing/caller.rb`](caller~2erb.md) · approximate · constant `Billing::Refund::Error` · [`app/services/billing/caller.rb:4`](../../../../../../../app/services/billing/caller.rb#L4)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__services__billing__caller_T2erb["Ruby file caller.rb"]
  ruby_app___Aroot__app__services__billing__order_T2erb["Ruby file order.rb"]
  ruby_app___Aroot__app__services__billing__refund_T2erb["Ruby file refund.rb"]:::this
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  ruby_app___Aroot__app__services__billing__caller_T2erb -.-> ruby_app___Aroot__app__services__billing__refund_T2erb
  ruby_app___Aroot__app__services__billing__refund_T2erb -.-> ruby_app___Aroot__app__services__billing__order_T2erb
  ruby_app___Aroot__app__services__billing__refund_T2erb -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__services__billing__refund_T2erb --> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
