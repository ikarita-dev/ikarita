---
type: Part
title: "folder app/services"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `.`](../../@root.md) › [folder `app`](../app.md) › folder `app/services`

# folder `app/services`

- Kind: folder
- Code: [`app/services/take_payment.rb`](../../../../../app/services/take_payment.rb)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [payment service `Stripe`](../../../outside-service/service-stripe.md) · exact · 1 relation of a part inside · [`app/services/take_payment.rb:8`](../../../../../app/services/take_payment.rb#L8)

## Used by

- [Rails controllers `app/controllers`](controllers.md) · approximate · 1 relation of a part inside · [`app/controllers/invoices_controller.rb:20`](../../../../../app/controllers/invoices_controller.rb#L20)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]
  ruby_app___Aroot__app__services["folder services"]:::this
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__services
  ruby_app___Aroot__app__services --> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  subgraph ruby_app___Aroot__app__services ["folder services"]
    ruby_app___Aroot__app__services__take_Upayment_T2erb["Ruby file take_payment.rb"]
  end
  ruby_app___Aroot__app__services__take_Upayment_T2erb --> outside_service__service_stripe
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__services__take_Upayment_T2erb
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/services/take_payment.rb`](services/take_payment~2erb.md) · Takes the payment of an invoice on a page of Stripe, and marks the invoice as paid. · uses 1, used by 1
