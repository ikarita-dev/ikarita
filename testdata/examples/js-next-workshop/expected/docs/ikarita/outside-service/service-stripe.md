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
- Code: [`package.json:13`](../../../package.json#L13)

## Used for

`bike-workshop › lib ›`

- [TypeScript file `lib/payments.ts`](../js-app/@root/lib/payments~2ets.md): The payment of an invoice with Stripe. Package `stripe`.

## What it does

- Package: `stripe ^20.0.0 in package.json`
- Variable that these files read: `STRIPE_SECRET_KEY`
- Variable that these files read: `STRIPE_WEBHOOK_SECRET`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [Next.js app `bike-workshop`](../js-app/@root.md) · exact · package `stripe`, and 1 relation of a part inside · [`package.json:13`](../../../package.json#L13)

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot("Next.js app bike-workshop · website")
  outside_service__service_stripe[/"payment service Stripe"/]:::this
  js_app___Aroot --> outside_service__service_stripe
  classDef this stroke-width:3px
```
