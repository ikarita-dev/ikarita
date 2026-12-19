---
type: Part
title: "folder app/services/billing"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/services`](../services.md) › folder `app/services/billing`

# folder `app/services/billing`

- Kind: folder
- Code: [`app/services/billing/refund.rb`](../../../../../../app/services/billing/refund.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [Rails models `app/models`](../models.md) · approximate · 1 relation of a part inside · [`app/services/billing/refund.rb:10`](../../../../../../app/services/billing/refund.rb#L10)
- [payment service `Stripe`](../../../../outside-service/service-stripe.md) · exact · 1 relation of a part inside · [`app/services/billing/refund.rb:9`](../../../../../../app/services/billing/refund.rb#L9)

## Used by

- [Rails controllers `app/controllers`](../controllers.md) · approximate · 1 relation of a part inside · [`app/controllers/orders_controller.rb:8`](../../../../../../app/controllers/orders_controller.rb#L8)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  ruby_app___Aroot__app__services__billing["folder billing"]:::this
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__services__billing
  ruby_app___Aroot__app__services__billing -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__services__billing --> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  subgraph ruby_app___Aroot__app__services__billing ["folder billing"]
    ruby_app___Aroot__app__services__billing__refund_T2erb["Ruby file refund.rb"]
  end
  ruby_app___Aroot__app__services__billing__refund_T2erb -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__services__billing__refund_T2erb --> outside_service__service_stripe
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__services__billing__refund_T2erb
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/services/billing/refund.rb`](billing/refund~2erb.md) · Gives the money back through Stripe. · uses 2, used by 1
