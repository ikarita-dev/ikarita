---
type: Part
title: "folder app/services/billing"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/services`](../services.md) › folder `app/services/billing`

# folder `app/services/billing`

- Kind: folder
- Code: [`app/services/billing/caller.rb`](../../../../../../app/services/billing/caller.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [Rails models `app/models`](../models.md) · approximate · 2 relations of parts inside · [`app/services/billing/compact.rb:3`](../../../../../../app/services/billing/compact.rb#L3)
- [payment service `Stripe`](../../../../outside-service/service-stripe.md) · exact · 1 relation of a part inside · [`app/services/billing/refund.rb:8`](../../../../../../app/services/billing/refund.rb#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  ruby_app___Aroot__app__services__billing["folder billing"]:::this
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  ruby_app___Aroot__app__services__billing -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__services__billing --> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 4 parts inside, 2 related parts outside and 5 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  subgraph ruby_app___Aroot__app__services__billing ["folder billing"]
    ruby_app___Aroot__app__services__billing__caller_T2erb["Ruby file caller.rb"]
    ruby_app___Aroot__app__services__billing__compact_T2erb["Ruby file compact.rb"]
    ruby_app___Aroot__app__services__billing__order_T2erb["Ruby file order.rb"]
    ruby_app___Aroot__app__services__billing__refund_T2erb["Ruby file refund.rb"]
  end
  ruby_app___Aroot__app__services__billing__caller_T2erb -.-> ruby_app___Aroot__app__services__billing__refund_T2erb
  ruby_app___Aroot__app__services__billing__compact_T2erb -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__services__billing__refund_T2erb -.-> ruby_app___Aroot__app__services__billing__order_T2erb
  ruby_app___Aroot__app__services__billing__refund_T2erb -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__services__billing__refund_T2erb --> outside_service__service_stripe
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/services/billing/caller.rb`](billing/caller~2erb.md) · No description in the code. · uses 1, used by 0
- [Ruby file `app/services/billing/compact.rb`](billing/compact~2erb.md) · No description in the code. · uses 1, used by 0

### Row 2

- [Ruby file `app/services/billing/order.rb`](billing/order~2erb.md) · No description in the code. · uses 0, used by 1
- [Ruby file `app/services/billing/refund.rb`](billing/refund~2erb.md) · No description in the code. · uses 3, used by 1
