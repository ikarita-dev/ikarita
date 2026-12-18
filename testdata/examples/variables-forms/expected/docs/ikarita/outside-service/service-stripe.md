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
- Code: [`rust/Cargo.toml:8`](../../../rust/Cargo.toml#L8)

## Used for

`forms ›`

- [module `forms::billing`](../crate/forms/billing.md): Uses the payment service. Package `async-stripe`.

`forms-web › src ›`

- [TypeScript file `web/src/pay.ts`](../js-app/web/src/pay~2ets.md): Uses the payment service. Package `stripe`.

`go ›`

- [Go package `go/report`](../go-module/go/report.md): Package report reads each form of a variable. Package `github.com/stripe/stripe-go/v82/customer`.

## What it does

- Package: `async-stripe ^0.39 in rust/Cargo.toml`
- Package: `github.com/stripe/stripe-go/v82 v82.1.0 in go/go.mod`
- Package: `stripe ^14.2.0 in web/package.json`
- Variable that these files read: `STRIPE_GO_GETENV`
- Variable that these files read: `STRIPE_GO_LOOKUP`
- Variable that these files read: `STRIPE_SECRET_KEY`
- Variable with its name: `STRIPE_BUN`
- Variable with its name: `STRIPE_DENO`
- Variable with its name: `STRIPE_DESTRUCTURED`
- Variable with its name: `STRIPE_META`
- Variable with its name: `STRIPE_PROCESS_DOT`
- Variable with its name: `STRIPE_PROCESS_TEMPLATE`
- Variable with its name: `STRIPE_PROCESS_TEXT`
- Variable with its name: `STRIPE_RENAMED`
- Variable with its name: `STRIPE_RUST_DOTENVY`
- Variable with its name: `STRIPE_RUST_ENV_MACRO`
- Variable with its name: `STRIPE_RUST_OPTION_ENV`
- Variable with its name: `STRIPE_RUST_SECRET`
- Variable with its name: `STRIPE_RUST_VAR`
- Variable with its name: `STRIPE_RUST_VAR_OS`
- Variable with its name: `STRIPE_RUST_WORKER_VAR`
- Variable with its name: `STRIPE_WORKER_ENV`
- Variable with its name: `STRIPE_WORKER_MEMBER`
- Variable with its name: `STRIPE_WORKER_THIS`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [crate `forms`](../crate/forms.md) · exact · package `async-stripe`, and 1 relation of a part inside · [`rust/Cargo.toml:8`](../../../rust/Cargo.toml#L8)
- [Go module `go`](../go-module/go.md) · exact · 1 relation of a part inside · [`go/report/report.go:7`](../../../go/report/report.go#L7)
- [library `web`](../js-app/web.md) · exact · package `stripe`, and 1 relation of a part inside · [`web/package.json:5`](../../../web/package.json#L5)

## Neighbours

```mermaid
flowchart TB
  crate__forms("crate forms · library")
  go_module__go{{"Go module go"}}
  js_app__web("library web")
  outside_service__service_stripe[/"payment service Stripe"/]:::this
  crate__forms --> outside_service__service_stripe
  go_module__go --> outside_service__service_stripe
  js_app__web --> outside_service__service_stripe
  classDef this stroke-width:3px
```
