---
type: Part
title: "module api::billing"
description: "The bills of the orders."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `api`](../api.md) › module `api::billing`

# module `api::billing`

- Kind: module
- Code: [`crates/api/src/billing.rs`](../../../../crates/api/src/billing.rs)

## What it does

> The bills of the orders.

## Entry points and pages

None.

## Uses

- [payment service `Stripe`](../../outside-service/service-stripe.md) · exact · package `async-stripe` · [`crates/api/src/billing.rs:3`](../../../../crates/api/src/billing.rs#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__api__billing["module billing"]:::this
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  crate__api__billing --> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
