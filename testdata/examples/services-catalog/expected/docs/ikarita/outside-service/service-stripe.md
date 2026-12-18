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
- Code: [`crates/api/Cargo.toml:8`](../../../crates/api/Cargo.toml#L8)

## Used for

`api ›`

- [module `api::billing`](../crate/api/billing.md): The bills of the orders. Package `async-stripe`.

`web › src ›`

- [TypeScript file `web/src/main.ts`](../js-app/web/src/main~2ets.md): The start of the shop website. Package `@stripe/stripe-js`.
- [TypeScript file `web/src/pay.ts`](../js-app/web/src/pay~2ets.md): Takes the payment of an order. Package `stripe`.

## What it does

- Package: `@stripe/stripe-js ^4.1.0 in web/package.json`
- Package: `async-stripe ^0.39 in crates/api/Cargo.toml`
- Package: `stripe ^14.2.0 in web/package.json`
- Variable that these files read: `STRIPE_SECRET_KEY`
- Variable with its name: `STRIPE_WEBHOOK_SECRET`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [crate `api`](../crate/api.md) · exact · package `async-stripe`, and 1 relation of a part inside · [`crates/api/Cargo.toml:8`](../../../crates/api/Cargo.toml#L8)
- [Vite website `web`](../js-app/web.md) · exact · package `@stripe/stripe-js`, package `stripe`, and 2 relations of parts inside · [`web/package.json:7`](../../../web/package.json#L7)

## Neighbours

```mermaid
flowchart TB
  crate__api("crate api · library")
  js_app__web("Vite website web")
  outside_service__service_stripe[/"payment service Stripe"/]:::this
  crate__api --> outside_service__service_stripe
  js_app__web --> outside_service__service_stripe
  classDef this stroke-width:3px
```
