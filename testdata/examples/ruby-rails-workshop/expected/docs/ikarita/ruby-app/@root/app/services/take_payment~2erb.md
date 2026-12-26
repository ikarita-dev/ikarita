---
type: Part
title: "Ruby file app/services/take_payment.rb"
description: "Takes the payment of an invoice on a page of Stripe, and marks the invoice as paid."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/services`](../services.md) › Ruby file `app/services/take_payment.rb`

# Ruby file `app/services/take_payment.rb`

- Kind: Ruby file
- Code: [`app/services/take_payment.rb`](../../../../../../app/services/take_payment.rb)

## What it does

> Takes the payment of an invoice on a page of Stripe, and marks the invoice as paid.

## Entry points and pages

None.

## Uses

- [payment service `Stripe`](../../../../outside-service/service-stripe.md) · exact · package `stripe` · [`app/services/take_payment.rb:8`](../../../../../../app/services/take_payment.rb#L8)

## Used by

- [Rails controllers `app/controllers`](../controllers.md) · approximate · 1 relation of a part inside · [`app/controllers/invoices_controller.rb:20`](../../../../../../app/controllers/invoices_controller.rb#L20)

## Addresses to check

- `/invoices/:id/paid`, `/invoices/:id/pay`

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__services__take_Upayment_T2erb["Ruby file take_payment.rb"]:::this
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  ruby_app___Aroot__app__services__take_Upayment_T2erb --> outside_service__service_stripe
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__services__take_Upayment_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
