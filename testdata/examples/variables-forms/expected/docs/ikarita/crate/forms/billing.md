---
type: Part
title: "module forms::billing"
description: "Uses the payment service."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `forms`](../forms.md) › module `forms::billing`

# module `forms::billing`

- Kind: module
- Code: [`rust/src/billing.rs`](../../../../rust/src/billing.rs)

## What it does

> Uses the payment service.

## Entry points and pages

None.

## Uses

- [payment service `Stripe`](../../outside-service/service-stripe.md) · exact · package `async-stripe` · [`rust/src/billing.rs:4`](../../../../rust/src/billing.rs#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__forms__billing["module billing"]:::this
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  crate__forms__billing --> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
