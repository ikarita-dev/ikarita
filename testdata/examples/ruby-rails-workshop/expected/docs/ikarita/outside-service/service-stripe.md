---
type: Part
title: "payment service Stripe"
description: "Payment service."
x-ikarita-format: "1"
---

[Map](../README.md) › payment service `Stripe`

# payment service `Stripe`

- Kind: payment service
- Role: outside service
- Code: [`Gemfile:14`](../../../Gemfile#L14)

## Used for

`. ›`

- [settings `config`](../ruby-app/@root/config.md): Settings: files `8 .rb, 2 .yml`. Package `stripe`.

`. › app › services ›`

- [Ruby file `app/services/take_payment.rb`](../ruby-app/@root/app/services/take_payment~2erb.md): Takes the payment of an invoice on a page of Stripe, and marks the invoice as paid. Package `stripe`.

## What it does

- Package: `stripe ~> 13.0 in Gemfile`
- Variable that these files read: `STRIPE_SECRET_KEY`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [Rails app `.`](../ruby-app/@root.md) · exact · package `stripe`, and 2 relations of parts inside · [`Gemfile:14`](../../../Gemfile#L14)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot("Rails app . · website")
  outside_service__service_stripe[/"payment service Stripe"/]:::this
  ruby_app___Aroot --> outside_service__service_stripe
  classDef this stroke-width:3px
```
