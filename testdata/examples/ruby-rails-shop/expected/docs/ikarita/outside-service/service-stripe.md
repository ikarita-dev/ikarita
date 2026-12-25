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
- Code: [`Gemfile:9`](../../../Gemfile#L9)

## Used for

`. ›`

- [settings `config`](../ruby-app/@root/config.md): Settings: files `2 .rb, 1 .yml`. Package `stripe`.

`. › app › services › billing ›`

- [Ruby file `app/services/billing/refund.rb`](../ruby-app/@root/app/services/billing/refund~2erb.md): Gives the money back through Stripe. Package `stripe`.

## What it does

- Package: `stripe in Gemfile`
- Variable that these files read: `STRIPE_SECRET_KEY`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [Rails app `.`](../ruby-app/@root.md) · exact · package `stripe`, and 2 relations of parts inside · [`Gemfile:9`](../../../Gemfile#L9)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot("Rails app . · website")
  outside_service__service_stripe[/"payment service Stripe"/]:::this
  ruby_app___Aroot --> outside_service__service_stripe
  classDef this stroke-width:3px
```
